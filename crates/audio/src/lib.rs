// provenance: reimplemented — evidence: RIFF/WAVE spec, FMOD mixer semantics (docs)
//
// audio: camada de áudio para Netherite (FMOD → PipeWire/PulseAudio/ALSA).
// Implementa parsing de WAV e mixer básico em software.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a RIFF/WAVE file")]
    NotWave,
    #[error("unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("truncated data")]
    Truncated,
    #[error("invalid chunk: {0}")]
    BadChunk(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    PcmU8,
    PcmI16,
    PcmI24,
    PcmI32,
    PcmF32,
}

#[derive(Debug, Clone)]
pub struct WavHeader {
    pub channels: u16,
    pub sample_rate: u32,
    pub bits_per_sample: u16,
    pub format: SampleFormat,
    pub data_offset: usize,
    pub data_size: u32,
    pub num_frames: u32,
}

impl WavHeader {
    pub fn bytes_per_frame(&self) -> usize {
        self.channels as usize * (self.bits_per_sample as usize / 8)
    }
    pub fn duration_secs(&self) -> f64 {
        if self.sample_rate == 0 {
            0.0
        } else {
            self.num_frames as f64 / self.sample_rate as f64
        }
    }
}

/// Parseia header WAV (RIFF). Retorna header e offset do PCM.
pub fn parse_wav(bytes: &[u8]) -> Result<WavHeader, AudioError> {
    if bytes.len() < 12 {
        return Err(AudioError::Truncated);
    }
    if &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(AudioError::NotWave);
    }
    let mut pos = 12usize;
    let mut fmt_found = false;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits = 0u16;
    let mut format_tag = 0u16;
    let mut data_offset = 0usize;
    let mut data_size = 0u32;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        if pos + chunk_size > bytes.len() {
            return Err(AudioError::Truncated);
        }
        if chunk_id == b"fmt " {
            if chunk_size < 16 {
                return Err(AudioError::BadChunk("fmt too small".into()));
            }
            format_tag = u16::from_le_bytes(bytes[pos..pos + 2].try_into().unwrap());
            channels = u16::from_le_bytes(bytes[pos + 2..pos + 4].try_into().unwrap());
            sample_rate = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap());
            // byte rate (pos+8), block align (pos+12)
            bits = u16::from_le_bytes(bytes[pos + 14..pos + 16].try_into().unwrap());
            fmt_found = true;
        } else if chunk_id == b"data" {
            data_offset = pos;
            data_size = chunk_size as u32;
        }
        pos += chunk_size;
        // chunks são word-aligned
        if chunk_size % 2 == 1 {
            pos += 1;
        }
    }

    if !fmt_found {
        return Err(AudioError::BadChunk("no fmt chunk".into()));
    }
    if data_size == 0 {
        return Err(AudioError::BadChunk("no data chunk".into()));
    }

    let format = match (format_tag, bits) {
        (1, 8) => SampleFormat::PcmU8,
        (1, 16) => SampleFormat::PcmI16,
        (1, 24) => SampleFormat::PcmI24,
        (1, 32) => SampleFormat::PcmI32,
        (3, 32) => SampleFormat::PcmF32,
        _ => {
            return Err(AudioError::UnsupportedFormat(format!(
                "tag={} bits={}",
                format_tag, bits
            )))
        }
    };

    let bpf = channels as usize * (bits as usize / 8);
    let num_frames = if bpf > 0 { data_size / bpf as u32 } else { 0 };

    Ok(WavHeader {
        channels,
        sample_rate,
        bits_per_sample: bits,
        format,
        data_offset,
        data_size,
        num_frames,
    })
}

/// Converte PCM i16 interleaved para f32 normalizado [-1,1].
pub fn pcm16_to_f32(bytes: &[u8]) -> Vec<f32> {
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i + 2 <= bytes.len() {
        let v = i16::from_le_bytes([bytes[i], bytes[i + 1]]);
        out.push(v as f32 / 32768.0);
        i += 2;
    }
    out
}

/// Mixer simples: soma canais com clamp.
pub struct Mixer {
    pub channels: usize,
    pub sample_rate: u32,
    pub buffer: Vec<f32>,
}

impl Mixer {
    pub fn new(channels: usize, sample_rate: u32, frames: usize) -> Self {
        Self {
            channels,
            sample_rate,
            buffer: vec![0.0; channels * frames],
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(0.0);
    }

    /// Mixa uma fonte (interleaved f32) com ganho.
    pub fn mix_source(&mut self, source: &[f32], gain: f32, offset_frames: usize) {
        let ch = self.channels;
        let total_frames = self.buffer.len() / ch;
        let src_frames = source.len() / ch;
        for f in 0..src_frames {
            let dst = offset_frames + f;
            if dst >= total_frames {
                break;
            }
            for c in 0..ch {
                let si = f * ch + c;
                let di = dst * ch + c;
                if si < source.len() && di < self.buffer.len() {
                    self.buffer[di] += source[si] * gain;
                }
            }
        }
    }

    /// Clamp final para [-1,1].
    pub fn clamp(&mut self) {
        for v in &mut self.buffer {
            *v = v.clamp(-1.0, 1.0);
        }
    }

    pub fn peak(&self) -> f32 {
        self.buffer.iter().fold(0.0f32, |a, &b| a.max(b.abs()))
    }
}

// ---------------------------------------------------------------------------
// Efeitos de áudio (DSP) — reverb, delay, ganho, pan 3D.
// ---------------------------------------------------------------------------

/// Aplica ganho (volume) a um buffer interleaved.
pub fn apply_gain(samples: &mut [f32], gain: f32) {
    for s in samples.iter_mut() {
        *s *= gain;
    }
}

/// Pan estéreo: distribui um sinal mono em L/R conforme posição (-1..1).
pub fn apply_stereo_pan(mono: &[f32], out: &mut [f32], pan: f32) {
    // pan: -1.0 = esquerda, 0.0 = centro, 1.0 = direita
    let p = pan.clamp(-1.0, 1.0);
    let left_gain = ((1.0 - p) * 0.5).sqrt();
    let right_gain = ((1.0 + p) * 0.5).sqrt();
    let n = mono.len().min(out.len() / 2);
    for i in 0..n {
        out[i * 2] += mono[i] * left_gain;
        out[i * 2 + 1] += mono[i] * right_gain;
    }
}

/// Reverb simples por feedback delay (comb filter).
pub struct Reverb {
    pub delay_samples: usize,
    pub feedback: f32,
    pub wet: f32,
    buf: Vec<f32>,
    pos: usize,
}

impl Reverb {
    pub fn new(delay_samples: usize, feedback: f32, wet: f32) -> Self {
        Self {
            delay_samples: delay_samples.max(1),
            feedback: feedback.clamp(0.0, 0.99),
            wet: wet.clamp(0.0, 1.0),
            buf: vec![0.0; delay_samples.max(1)],
            pos: 0,
        }
    }

    /// Processa um sample mono e retorna o sample com reverb.
    pub fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.pos];
        let out = input + delayed * self.wet;
        self.buf[self.pos] = input + delayed * self.feedback;
        self.pos = (self.pos + 1) % self.buf.len();
        out
    }

    /// Processa um buffer mono in-place.
    pub fn process_buffer(&mut self, buf: &mut [f32]) {
        for s in buf.iter_mut() {
            *s = self.process(*s);
        }
    }
}

/// Captura de microfone via arecord (ALSA) — subprocesso.
pub struct MicrophoneCapture {
    child: std::process::Child,
    channels: u16,
    #[allow(dead_code)]
    sample_rate: u32,
}

impl MicrophoneCapture {
    /// Inicia captura de áudio do microfone padrão.
    /// Retorna None se arecord não estiver disponível.
    pub fn start(channels: u16, sample_rate: u32) -> Option<Self> {
        let mut cmd = std::process::Command::new("arecord");
        cmd.args([
            "-f",
            "S16_LE",
            "-r",
            &sample_rate.to_string(),
            "-c",
            &channels.to_string(),
            "-t",
            "raw",
            "-",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
        let child = cmd.spawn().ok()?;
        Some(Self {
            child,
            channels,
            sample_rate,
        })
    }

    /// Lê até `frames` frames de PCM i16 do microfone. Retorna samples f32 interleaved.
    pub fn read(&mut self, frames: usize) -> Result<Vec<f32>, AudioError> {
        use std::io::Read;
        let bytes_needed = frames * self.channels as usize * 2;
        let mut buf = vec![0u8; bytes_needed];
        if let Some(stdout) = self.child.stdout.as_mut() {
            let n = stdout.read(&mut buf).map_err(AudioError::Io)?;
            let mut out = Vec::with_capacity(n / 2);
            let mut i = 0;
            while i + 2 <= n {
                let v = i16::from_le_bytes([buf[i], buf[i + 1]]);
                out.push(v as f32 / 32768.0);
                i += 2;
            }
            Ok(out)
        } else {
            Err(AudioError::UnsupportedFormat("no stdout".into()))
        }
    }

    pub fn stop(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Detecta backend de captura disponível.
pub fn detect_capture_backend() -> Option<&'static str> {
    ["arecord", "parec", "pw-cat"].into_iter().find(|c| {
        std::process::Command::new("which")
            .arg(c)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_wav(channels: u16, rate: u32, bits: u16, samples: &[i16]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        let data_size = samples.len() * 2;
        let file_size = 36 + data_size;
        out.extend_from_slice(&(file_size as u32).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes()); // PCM
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        let byte_rate = rate * channels as u32 * (bits as u32 / 8);
        out.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = channels * (bits / 8);
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&bits.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(data_size as u32).to_le_bytes());
        for s in samples {
            out.extend_from_slice(&s.to_le_bytes());
        }
        out
    }

    #[test]
    fn parse_wav_basic() {
        let samples = [100i16, -100, 200, -200];
        let bytes = make_wav(2, 44100, 16, &samples);
        let h = parse_wav(&bytes).unwrap();
        assert_eq!(h.channels, 2);
        assert_eq!(h.sample_rate, 44100);
        assert_eq!(h.bits_per_sample, 16);
        assert_eq!(h.format, SampleFormat::PcmI16);
        assert_eq!(h.num_frames, 2);
    }

    #[test]
    fn parse_wav_not_wave() {
        assert!(matches!(
            parse_wav(b"HELLO WORLD!!!"),
            Err(AudioError::NotWave)
        ));
    }

    #[test]
    fn parse_wav_truncated() {
        assert!(matches!(parse_wav(b"RIFF"), Err(AudioError::Truncated)));
    }

    #[test]
    fn pcm16_to_f32_len() {
        let bytes = [0u8, 64, 0, 0]; // two samples? actually 2 bytes = 1 sample
        let v = pcm16_to_f32(&bytes);
        assert_eq!(v.len(), 2); // 4 bytes / 2
    }

    #[test]
    fn mixer_mix_and_clamp() {
        let mut m = Mixer::new(1, 44100, 4);
        let src = [0.5f32, 0.5, 0.5, 0.5];
        m.mix_source(&src, 1.0, 0);
        m.clamp();
        assert!((m.buffer[0] - 0.5).abs() < 1e-6);
        assert!(m.peak() <= 1.0);
    }

    #[test]
    fn mixer_overflow_clamps() {
        let mut m = Mixer::new(1, 44100, 2);
        let src = [0.8f32, 0.8];
        m.mix_source(&src, 1.0, 0);
        m.mix_source(&src, 1.0, 0);
        m.clamp();
        assert!((m.buffer[0] - 1.0).abs() < 1e-6); // 1.6 clamped to 1.0
    }

    #[test]
    fn wav_duration() {
        let samples = [0i16; 44100];
        let bytes = make_wav(1, 44100, 16, &samples);
        let h = parse_wav(&bytes).unwrap();
        assert!((h.duration_secs() - 1.0).abs() < 1e-6);
    }
}

// ---------------------------------------------------------------------------
// Saída de áudio (PipeWire / PulseAudio / ALSA) via comandos externos.
// ---------------------------------------------------------------------------

use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBackend {
    PipeWire,
    PulseAudio,
    Alsa,
}

impl AudioBackend {
    pub fn command(&self) -> &'static str {
        match self {
            AudioBackend::PipeWire => "pw-play",
            AudioBackend::PulseAudio => "paplay",
            AudioBackend::Alsa => "aplay",
        }
    }
}

/// Detecta backend disponível no PATH (PipeWire preferido).
pub fn detect_backend() -> Option<AudioBackend> {
    [
        AudioBackend::PipeWire,
        AudioBackend::PulseAudio,
        AudioBackend::Alsa,
    ]
    .into_iter()
    .find(|b| command_exists(b.command()))
}

fn command_exists(name: &str) -> bool {
    Command::new("which")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[derive(Debug)]
pub struct AudioOutput {
    pub backend: AudioBackend,
}

impl AudioOutput {
    pub fn new(backend: AudioBackend) -> Self {
        Self { backend }
    }

    /// Toca um arquivo WAV via backend. Falha explicitamente se o comando falhar.
    pub fn play_file(&self, path: &std::path::Path) -> Result<(), AudioError> {
        let status = Command::new(self.backend.command())
            .arg(path)
            .status()
            .map_err(AudioError::Io)?;
        if !status.success() {
            return Err(AudioError::UnsupportedFormat(format!(
                "backend {} exited with {:?}",
                self.backend.command(),
                status.code()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod output_tests {
    use super::*;

    #[test]
    fn backend_command_names() {
        assert_eq!(AudioBackend::PipeWire.command(), "pw-play");
        assert_eq!(AudioBackend::PulseAudio.command(), "paplay");
        assert_eq!(AudioBackend::Alsa.command(), "aplay");
    }

    #[test]
    fn detect_backend_returns_option() {
        // Apenas verifica que não panica; resultado depende do ambiente.
        let _ = detect_backend();
    }
}

/// Stream de áudio contínuo: mantém o backend aberto e aceita chunks de PCM.
pub struct AudioStream {
    child: std::process::Child,
    channels: u16,
    sample_rate: u32,
    header_written: bool,
}

impl AudioStream {
    fn write_wav_header(&mut self, total_samples: u32) -> Result<(), AudioError> {
        use std::io::Write;
        let data_size = total_samples as usize * 2;
        let file_size = 36 + data_size;
        let mut hdr: Vec<u8> = Vec::with_capacity(44);
        hdr.extend_from_slice(b"RIFF");
        hdr.extend_from_slice(&(file_size as u32).to_le_bytes());
        hdr.extend_from_slice(b"WAVE");
        hdr.extend_from_slice(b"fmt ");
        hdr.extend_from_slice(&16u32.to_le_bytes());
        hdr.extend_from_slice(&1u16.to_le_bytes());
        hdr.extend_from_slice(&self.channels.to_le_bytes());
        hdr.extend_from_slice(&self.sample_rate.to_le_bytes());
        let byte_rate = self.sample_rate * self.channels as u32 * 2;
        hdr.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = self.channels * 2;
        hdr.extend_from_slice(&block_align.to_le_bytes());
        hdr.extend_from_slice(&16u16.to_le_bytes());
        hdr.extend_from_slice(b"data");
        // data size unknown for streaming; use max u32 placeholder
        hdr.extend_from_slice(&0xFFFFFFFFu32.to_le_bytes());
        if let Some(stdin) = self.child.stdin.as_mut() {
            stdin.write_all(&hdr).map_err(AudioError::Io)?;
        }
        self.header_written = true;
        let _ = total_samples;
        Ok(())
    }

    /// Escreve um chunk de samples f32 (interleaved) no stream.
    pub fn write_chunk(&mut self, samples: &[f32]) -> Result<(), AudioError> {
        use std::io::Write;
        if !self.header_written {
            self.write_wav_header(0)?;
        }
        let mut pcm: Vec<u8> = Vec::with_capacity(samples.len() * 2);
        for &s in samples {
            let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
            pcm.extend_from_slice(&v.to_le_bytes());
        }
        if let Some(stdin) = self.child.stdin.as_mut() {
            stdin.write_all(&pcm).map_err(AudioError::Io)?;
            stdin.flush().map_err(AudioError::Io)?;
        }
        Ok(())
    }

    /// Finaliza o stream e aguarda o backend encerrar.
    pub fn finish(mut self) -> Result<(), AudioError> {
        // fechar stdin
        drop(self.child.stdin.take());
        let status = self.child.wait().map_err(AudioError::Io)?;
        if !status.success() {
            return Err(AudioError::UnsupportedFormat(format!(
                "backend exited with {:?}",
                status.code()
            )));
        }
        Ok(())
    }
}

impl AudioOutput {
    /// Abre um stream contínuo de PCM. O backend é iniciado uma vez.
    pub fn open_stream(&self, channels: u16, sample_rate: u32) -> Result<AudioStream, AudioError> {
        let child = std::process::Command::new(self.backend.command())
            .arg("-")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(AudioError::Io)?;
        Ok(AudioStream {
            child,
            channels,
            sample_rate,
            header_written: false,
        })
    }

    /// Toca PCM (interleaved f32) gerando WAV em memória e enviando ao backend via stdin.
    pub fn play_pcm(
        &self,
        channels: u16,
        sample_rate: u32,
        samples: &[f32],
    ) -> Result<(), AudioError> {
        // Converte f32 -> i16
        let mut pcm: Vec<i16> = Vec::with_capacity(samples.len());
        for &s in samples {
            let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
            pcm.push(v);
        }
        // Gera WAV em memória
        let mut wav: Vec<u8> = Vec::new();
        wav.extend_from_slice(b"RIFF");
        let data_size = pcm.len() * 2;
        let file_size = 36 + data_size;
        wav.extend_from_slice(&(file_size as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVE");
        wav.extend_from_slice(b"fmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
        wav.extend_from_slice(&channels.to_le_bytes());
        wav.extend_from_slice(&sample_rate.to_le_bytes());
        let byte_rate = sample_rate * channels as u32 * 2;
        wav.extend_from_slice(&byte_rate.to_le_bytes());
        let block_align = channels * 2;
        wav.extend_from_slice(&block_align.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data_size as u32).to_le_bytes());
        for s in &pcm {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        // Envia via stdin
        use std::io::Write;
        let mut child = std::process::Command::new(self.backend.command())
            .arg("-") // stdin
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(AudioError::Io)?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(&wav).map_err(AudioError::Io)?;
            drop(stdin);
        }
        let status = child.wait().map_err(AudioError::Io)?;
        if !status.success() {
            return Err(AudioError::UnsupportedFormat(format!(
                "backend {} exited with {:?}",
                self.backend.command(),
                status.code()
            )));
        }
        Ok(())
    }
}
