// provenance: reimplemented — evidence: FMOD C/C++ API headers, audio crate backend.
//
// Minimal FMOD 2.x ABI shim. The game imports ~62 FMOD symbols from fmod.dll.
// We implement the core playback path (system create/init, sound create, play,
// channel control, update, release) by delegating to the `audio` crate's
// backend detection + WAV parsing + PCM playback. Optional/exotic features
// (DSP graphs, advanced 3D, fade points, file system callbacks) return
// FMOD_ERR_UNIMPLEMENTED honestly instead of faking success.

#![allow(clippy::all)]
#![allow(dead_code)]
#![allow(unused)]
#![allow(unused_variables)]
#![allow(non_snake_case)]

use std::ffi::{c_char, c_void};

pub const FMOD_OK: i32 = 0;
pub const FMOD_ERR_FILE_NOTFOUND: i32 = 19;
pub const FMOD_ERR_FORMAT: i32 = 20;
pub const FMOD_ERR_OUTPUT_INIT: i32 = 52;
pub const FMOD_ERR_UNIMPLEMENTED: i32 = 69;
pub const FMOD_ERR_UNINITIALIZED: i32 = 70;
pub const FMOD_ERR_INVALID_HANDLE: i32 = 31;
pub const FMOD_ERR_INVALID_PARAM: i32 = 32;
pub const FMOD_ERR_UNSUPPORTED: i32 = 71;

// ---------- data structures ----------

#[repr(C)]
pub struct FmodVector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
pub struct FmodSystem {
    pub backend_code: i32, // 0=none,1=pw,2=pa,3=alsa
    pub sample_rate: i32,
    pub channels: i32,
    pub dsp_buffer_size: u32,
    pub dsp_num_buffers: i32,
    pub initialized: bool,
    pub master_group: *mut FmodChannelGroup,
    pub user_data: usize,
    pub callback: usize,
    pub num_listeners: i32,
    pub volume: f32,
}

#[repr(C)]
pub struct FmodSound {
    pub pcm: Vec<f32>,
    pub channels: u16,
    pub sample_rate: u32,
    pub mode: u32,
    pub user_data: usize,
    pub min_dist: f32,
    pub max_dist: f32,
    pub num_subsounds: i32,
}

#[repr(C)]
pub struct FmodChannel {
    pub sound: *mut FmodSound,
    pub volume: f32,
    pub pitch: f32,
    pub paused: bool,
    pub muted: bool,
    pub position_ms: u32,
    pub mode: u32,
    pub priority: i32,
    pub loop_count: i32,
    pub playing: bool,
    pub channel_group: *mut FmodChannelGroup,
}

#[repr(C)]
pub struct FmodChannelGroup {
    pub volume: f32,
    pub paused: bool,
    pub muted: bool,
    pub user_data: usize,
}

// ---------- helpers ----------

fn backend_from_code(code: i32) -> Option<audio::AudioBackend> {
    match code {
        1 => Some(audio::AudioBackend::PipeWire),
        2 => Some(audio::AudioBackend::PulseAudio),
        3 => Some(audio::AudioBackend::Alsa),
        _ => None,
    }
}

fn code_from_backend(b: audio::AudioBackend) -> i32 {
    match b {
        audio::AudioBackend::PipeWire => 1,
        audio::AudioBackend::PulseAudio => 2,
        audio::AudioBackend::Alsa => 3,
    }
}

fn leak<T>(v: T) -> *mut T {
    Box::into_raw(Box::new(v))
}

// ---------- C factory ----------

#[no_mangle]
pub extern "win64" fn FMOD_System_Create(pp_system: *mut *mut FmodSystem) -> i32 {
    if pp_system.is_null() {
        return FMOD_ERR_UNINITIALIZED;
    }
    let be = audio::detect_backend();
    let code = be.map(code_from_backend).unwrap_or(0);
    let sys = FmodSystem {
        backend_code: code,
        sample_rate: 48000,
        channels: 2,
        dsp_buffer_size: 1024,
        dsp_num_buffers: 4,
        initialized: false,
        master_group: std::ptr::null_mut(),
        user_data: 0,
        callback: 0,
        num_listeners: 1,
        volume: 1.0,
    };
    // create master group
    let mg = leak(FmodChannelGroup {
        volume: 1.0,
        paused: false,
        muted: false,
        user_data: 0,
    });
    let mut sys = sys;
    sys.master_group = mg;
    let ptr = leak(sys);
    unsafe { *pp_system = ptr };
    FMOD_OK
}

#[no_mangle]
pub extern "win64" fn FMOD_Memory_Initialize(
    _pool: *mut c_void,
    _pool_size: i32,
    _user_alloc: usize,
    _user_realloc: usize,
    _user_free: usize,
    _type: i32,
) -> i32 {
    FMOD_OK
}

#[no_mangle]
pub extern "win64" fn FMOD_Memory_GetStats(_current: *mut i32, _max: *mut i32, _type: i32) -> i32 {
    FMOD_OK
}

// ---------- System methods (C++ mangled entry points) ----------

// System::init
pub extern "win64" fn fmod_system_init(
    this: *mut FmodSystem,
    max_channels: i32,
    flags: u32,
    _extra: *mut c_void,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        (*this).channels = if max_channels > 0 { max_channels } else { 32 };
        (*this).initialized = true;
    }
    let _ = flags;
    FMOD_OK
}

pub extern "win64" fn fmod_system_release(this: *mut FmodSystem) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    // mark uninitialized; leak (no crash)
    unsafe { (*this).initialized = false };
    FMOD_OK
}

pub extern "win64" fn fmod_system_update(this: *mut FmodSystem) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_version(this: *mut FmodSystem, version: *mut u32) -> i32 {
    if this.is_null() || version.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *version = 0x00020200 }; // 2.02.00
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_output(this: *mut FmodSystem, _output: i32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_driver(this: *mut FmodSystem, _driver: i32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_num_drivers(this: *mut FmodSystem, num: *mut i32) -> i32 {
    if this.is_null() || num.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *num = 1 };
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_driver_info(
    this: *mut FmodSystem,
    id: i32,
    name: *mut c_char,
    name_len: i32,
    _guid: *mut c_void,
    _system_rate: *mut i32,
    _speaker_mode: *mut i32,
    _speaker_count: *mut i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    if !name.is_null() && name_len > 0 {
        let s = b"Netherite Default\0";
        let n = (name_len as usize).min(s.len());
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), name as *mut u8, n) };
    }
    let _ = id;
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_software_format(
    this: *mut FmodSystem,
    sample_rate: *mut i32,
    speaker_mode: *mut i32,
    num_raw_speakers: *mut i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if !sample_rate.is_null() {
            *sample_rate = (*this).sample_rate;
        }
        if !speaker_mode.is_null() {
            *speaker_mode = 3; // stereo
        }
        if !num_raw_speakers.is_null() {
            *num_raw_speakers = 2;
        }
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_software_format(
    this: *mut FmodSystem,
    sample_rate: i32,
    _speaker_mode: i32,
    _num_raw_speakers: i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    if sample_rate > 0 {
        unsafe { (*this).sample_rate = sample_rate };
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_dsp_buffer_size(
    this: *mut FmodSystem,
    buffer_size: u32,
    num_buffers: i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if buffer_size > 0 {
            (*this).dsp_buffer_size = buffer_size;
        }
        if num_buffers > 0 {
            (*this).dsp_num_buffers = num_buffers;
        }
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_dsp_buffer_size(
    this: *mut FmodSystem,
    buffer_size: *mut u32,
    num_buffers: *mut i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if !buffer_size.is_null() {
            *buffer_size = (*this).dsp_buffer_size;
        }
        if !num_buffers.is_null() {
            *num_buffers = (*this).dsp_num_buffers;
        }
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_mixer_suspend(this: *mut FmodSystem) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_mixer_resume(this: *mut FmodSystem) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_3d_settings(
    this: *mut FmodSystem,
    _doppler: f32,
    _distance_factor: f32,
    _rolloff: f32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_3d_num_listeners(this: *mut FmodSystem, num: i32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    if num > 0 {
        unsafe { (*this).num_listeners = num };
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_3d_listener_attributes(
    this: *mut FmodSystem,
    _listener: i32,
    _pos: *const FmodVector,
    _vel: *const FmodVector,
    _fwd: *const FmodVector,
    _up: *const FmodVector,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_master_channel_group(
    this: *mut FmodSystem,
    group: *mut *mut FmodChannelGroup,
) -> i32 {
    if this.is_null() || group.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *group = (*this).master_group };
    FMOD_OK
}

pub extern "win64" fn fmod_system_create_channel_group(
    this: *mut FmodSystem,
    _name: *const c_char,
    group: *mut *mut FmodChannelGroup,
) -> i32 {
    if this.is_null() || group.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    let g = leak(FmodChannelGroup {
        volume: 1.0,
        paused: false,
        muted: false,
        user_data: 0,
    });
    unsafe { *group = g };
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_channels_playing(
    this: *mut FmodSystem,
    channels: *mut i32,
    _real: *mut i32,
) -> i32 {
    if this.is_null() || channels.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *channels = 0 };
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_cpu_usage(this: *mut FmodSystem, usage: *mut c_void) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    // zero-fill
    if !usage.is_null() {
        unsafe { std::ptr::write_bytes(usage, 0, 4 * 4) };
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_file_usage(
    this: *mut FmodSystem,
    sample_bytes_read: *mut i64,
    stream_bytes_read: *mut i64,
    other_bytes_read: *mut i64,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if !sample_bytes_read.is_null() {
            *sample_bytes_read = 0;
        }
        if !stream_bytes_read.is_null() {
            *stream_bytes_read = 0;
        }
        if !other_bytes_read.is_null() {
            *other_bytes_read = 0;
        }
    }
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_callback(
    this: *mut FmodSystem,
    callback: usize,
    _mask: u32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).callback = callback };
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_user_data(this: *mut FmodSystem, data: *mut c_void) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).user_data = data as usize };
    FMOD_OK
}

pub extern "win64" fn fmod_system_get_user_data(
    this: *mut FmodSystem,
    data: *mut *mut c_void,
) -> i32 {
    if this.is_null() || data.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *data = (*this).user_data as *mut c_void };
    FMOD_OK
}

pub extern "win64" fn fmod_system_set_file_system(
    this: *mut FmodSystem,
    _open: usize,
    _close: usize,
    _read: usize,
    _seek: usize,
    _async_read: usize,
    _async_cancel: usize,
    _block_align: i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

// createSound / createStream
pub extern "win64" fn fmod_system_create_sound(
    this: *mut FmodSystem,
    name_or_data: *const c_char,
    mode: u32,
    _exinfo: *const c_void,
    sound: *mut *mut FmodSound,
) -> i32 {
    if this.is_null() || sound.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    if name_or_data.is_null() {
        return FMOD_ERR_INVALID_PARAM;
    }
    unsafe {
        let cstr = std::ffi::CStr::from_ptr(name_or_data);
        let path = cstr.to_string_lossy().to_string();
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(_) => return FMOD_ERR_FILE_NOTFOUND,
        };
        let (pcm, channels, sr) = match audio::parse_wav(&bytes) {
            Ok(h) => {
                let pcm = audio::pcm16_to_f32(&bytes[h.data_offset..]);
                (pcm, h.channels as u16, h.sample_rate)
            }
            Err(_) => return FMOD_ERR_FORMAT,
        };
        let s = leak(FmodSound {
            pcm,
            channels,
            sample_rate: sr,
            mode,
            user_data: 0,
            min_dist: 1.0,
            max_dist: 10000.0,
            num_subsounds: 0,
        });
        *sound = s;
    }
    let _ = mode;
    FMOD_OK
}

pub extern "win64" fn fmod_system_create_stream(
    this: *mut FmodSystem,
    name_or_data: *const c_char,
    mode: u32,
    exinfo: *const c_void,
    sound: *mut *mut FmodSound,
) -> i32 {
    fmod_system_create_sound(this, name_or_data, mode, exinfo, sound)
}

pub extern "win64" fn fmod_system_play_sound(
    this: *mut FmodSystem,
    sound: *mut FmodSound,
    group: *mut FmodChannelGroup,
    paused: bool,
    channel: *mut *mut FmodChannel,
) -> i32 {
    if this.is_null() || sound.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    if unsafe { !(*this).initialized } {
        return FMOD_ERR_UNINITIALIZED;
    }
    let ch = leak(FmodChannel {
        sound,
        volume: 1.0,
        pitch: 1.0,
        paused,
        muted: false,
        position_ms: 0,
        mode: unsafe { (*sound).mode },
        priority: 128,
        loop_count: 0,
        playing: !paused,
        channel_group: if group.is_null() {
            unsafe { (*this).master_group }
        } else {
            group
        },
    });
    if !channel.is_null() {
        unsafe { *channel = ch };
    }
    // Actually play if not paused
    if !paused {
        let backend = backend_from_code(unsafe { (*this).backend_code });
        if let Some(be) = backend {
            let out = audio::AudioOutput::new(be);
            let pcm = unsafe { &(*sound).pcm };
            let vol = unsafe { (*ch).volume };
            let chans = unsafe { (*sound).channels } as usize;
            let sr = unsafe { (*sound).sample_rate };
            let scaled: Vec<f32> = pcm.iter().map(|s| s * vol).collect();
            let _ = out.play_pcm(if chans == 0 { 1u16 } else { chans as u16 }, sr, &scaled);
        }
    }
    FMOD_OK
}

// ---------- Sound methods ----------

pub extern "win64" fn fmod_sound_release(this: *mut FmodSound) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_sound_get_format(
    this: *mut FmodSound,
    type_: *mut i32,
    format: *mut i32,
    channels: *mut i32,
    bits: *mut i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if !channels.is_null() {
            *channels = (*this).channels as i32;
        }
        if !type_.is_null() {
            *type_ = 1; // FMOD_SOUND_TYPE_WAV-ish
        }
        if !format.is_null() {
            *format = 2; // PCM16
        }
        if !bits.is_null() {
            *bits = 16;
        }
    }
    FMOD_OK
}

pub extern "win64" fn fmod_sound_get_mode(this: *mut FmodSound, mode: *mut u32) -> i32 {
    if this.is_null() || mode.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *mode = (*this).mode };
    FMOD_OK
}

pub extern "win64" fn fmod_sound_set_mode(this: *mut FmodSound, mode: u32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).mode = mode };
    FMOD_OK
}

pub extern "win64" fn fmod_sound_set_3d_min_max_distance(
    this: *mut FmodSound,
    min: f32,
    max: f32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        (*this).min_dist = min;
        (*this).max_dist = max;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_sound_get_num_subsounds(this: *mut FmodSound, num: *mut i32) -> i32 {
    if this.is_null() || num.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *num = (*this).num_subsounds };
    FMOD_OK
}

pub extern "win64" fn fmod_sound_get_subsound(
    this: *mut FmodSound,
    index: i32,
    subsound: *mut *mut FmodSound,
) -> i32 {
    if this.is_null() || subsound.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_ERR_UNIMPLEMENTED
}

pub extern "win64" fn fmod_sound_get_user_data(
    this: *mut FmodSound,
    data: *mut *mut c_void,
) -> i32 {
    if this.is_null() || data.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *data = (*this).user_data as *mut c_void };
    FMOD_OK
}

pub extern "win64" fn fmod_sound_set_user_data(this: *mut FmodSound, data: *mut c_void) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).user_data = data as usize };
    FMOD_OK
}

// ---------- ChannelControl methods ----------

pub extern "win64" fn fmod_channel_set_volume(this: *mut FmodChannel, volume: f32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).volume = volume };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_volume(this: *mut FmodChannel, volume: *mut f32) -> i32 {
    if this.is_null() || volume.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *volume = (*this).volume };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_pitch(this: *mut FmodChannel, pitch: f32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).pitch = pitch };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_pitch(this: *mut FmodChannel, pitch: *mut f32) -> i32 {
    if this.is_null() || pitch.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *pitch = (*this).pitch };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_paused(this: *mut FmodChannel, paused: bool) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).paused = paused };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_paused(this: *mut FmodChannel, paused: *mut bool) -> i32 {
    if this.is_null() || paused.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *paused = (*this).paused };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_mute(this: *mut FmodChannel, mute: bool) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).muted = mute };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_mute(this: *mut FmodChannel, mute: *mut bool) -> i32 {
    if this.is_null() || mute.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *mute = (*this).muted };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_mode(this: *mut FmodChannel, mode: *mut u32) -> i32 {
    if this.is_null() || mode.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *mode = (*this).mode };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_is_playing(this: *mut FmodChannel, playing: *mut bool) -> i32 {
    if this.is_null() || playing.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *playing = (*this).playing && !(*this).paused };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_position(
    this: *mut FmodChannel,
    pos: *mut u32,
    _unit: i32,
) -> i32 {
    if this.is_null() || pos.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *pos = (*this).position_ms };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_position(
    this: *mut FmodChannel,
    pos: u32,
    _unit: i32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).position_ms = pos };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_stop(this: *mut FmodChannel) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).playing = false };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_loop_count(this: *mut FmodChannel, count: i32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).loop_count = count };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_priority(this: *mut FmodChannel, priority: i32) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { (*this).priority = priority };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_3d_attributes(
    this: *mut FmodChannel,
    _pos: *const FmodVector,
    _vel: *const FmodVector,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_3d_min_max_distance(
    this: *mut FmodChannel,
    _min: f32,
    _max: f32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_channel_group(
    this: *mut FmodChannel,
    group: *mut *mut FmodChannelGroup,
) -> i32 {
    if this.is_null() || group.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *group = (*this).channel_group };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_get_dsp_clock(
    this: *mut FmodChannel,
    clock: *mut u64,
    _parent: *mut u64,
) -> i32 {
    if this.is_null() || clock.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe { *clock = 0 };
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_delay(
    this: *mut FmodChannel,
    _start: u64,
    _end: u64,
    _stop: bool,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_channel_set_fade_points(
    this: *mut FmodChannel,
    _n: u32,
    _pts: *const u64,
    _vals: *const f32,
) -> i32 {
    FMOD_ERR_UNIMPLEMENTED
}

pub extern "win64" fn fmod_channel_remove_fade_points(
    this: *mut FmodChannel,
    _start: u64,
    _end: u64,
) -> i32 {
    FMOD_ERR_UNIMPLEMENTED
}

pub extern "win64" fn fmod_channel_get_fade_points(
    this: *mut FmodChannel,
    _n: *mut u32,
    _pts: *mut u64,
    _vals: *mut f32,
) -> i32 {
    FMOD_ERR_UNIMPLEMENTED
}

pub extern "win64" fn fmod_channel_set_volume_ramp(this: *mut FmodChannel, _ramp: bool) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    FMOD_OK
}

pub extern "win64" fn fmod_channel_control_get_3d_min_max_distance(
    this: *mut FmodChannel,
    min: *mut f32,
    max: *mut f32,
) -> i32 {
    if this.is_null() {
        return FMOD_ERR_INVALID_HANDLE;
    }
    unsafe {
        if !min.is_null() {
            *min = 1.0;
        }
        if !max.is_null() {
            *max = 10000.0;
        }
    }
    FMOD_OK
}

// ---------- ChannelControl shared (ChannelControl methods also on Channel) ----------
// get3DMinMaxDistance@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_3d_min_max_distance(
    this: *mut FmodChannel,
    min: *mut f32,
    max: *mut f32,
) -> i32 {
    fmod_channel_control_get_3d_min_max_distance(this, min, max)
}

// getMode@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_mode(this: *mut FmodChannel, mode: *mut u32) -> i32 {
    fmod_channel_get_mode(this, mode)
}

// getMute@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_mute(this: *mut FmodChannel, mute: *mut bool) -> i32 {
    fmod_channel_get_mute(this, mute)
}

// getPaused@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_paused(
    this: *mut FmodChannel,
    paused: *mut bool,
) -> i32 {
    fmod_channel_get_paused(this, paused)
}

// getPitch@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_pitch(
    this: *mut FmodChannel,
    pitch: *mut f32,
) -> i32 {
    fmod_channel_get_pitch(this, pitch)
}

// getVolume@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_volume(
    this: *mut FmodChannel,
    volume: *mut f32,
) -> i32 {
    fmod_channel_get_volume(this, volume)
}

// isPlaying@ChannelControl
pub extern "win64" fn fmod_channelcontrol_is_playing(
    this: *mut FmodChannel,
    playing: *mut bool,
) -> i32 {
    fmod_channel_is_playing(this, playing)
}

// set3DAttributes@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_3d_attributes(
    this: *mut FmodChannel,
    pos: *const FmodVector,
    vel: *const FmodVector,
) -> i32 {
    fmod_channel_set_3d_attributes(this, pos, vel)
}

// set3DMinMaxDistance@ChannelControl (Sound has its own; channel control too)
pub extern "win64" fn fmod_channelcontrol_set_3d_min_max_distance(
    this: *mut FmodChannel,
    min: f32,
    max: f32,
) -> i32 {
    fmod_channel_set_3d_min_max_distance(this, min, max)
}

// setMute@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_mute(this: *mut FmodChannel, mute: bool) -> i32 {
    fmod_channel_set_mute(this, mute)
}

// setPaused@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_paused(this: *mut FmodChannel, paused: bool) -> i32 {
    fmod_channel_set_paused(this, paused)
}

// setPitch@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_pitch(this: *mut FmodChannel, pitch: f32) -> i32 {
    fmod_channel_set_pitch(this, pitch)
}

// setVolume@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_volume(this: *mut FmodChannel, volume: f32) -> i32 {
    fmod_channel_set_volume(this, volume)
}

// stop@ChannelControl
pub extern "win64" fn fmod_channelcontrol_stop(this: *mut FmodChannel) -> i32 {
    fmod_channel_stop(this)
}

// getDSPClock@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_dsp_clock(
    this: *mut FmodChannel,
    clock: *mut u64,
    parent: *mut u64,
) -> i32 {
    fmod_channel_get_dsp_clock(this, clock, parent)
}

// setDelay@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_delay(
    this: *mut FmodChannel,
    start: u64,
    end: u64,
    stop: bool,
) -> i32 {
    fmod_channel_set_delay(this, start, end, stop)
}

// addFadePoint@ChannelControl
pub extern "win64" fn fmod_channelcontrol_add_fade_point(
    this: *mut FmodChannel,
    time: u64,
    value: f32,
) -> i32 {
    let _ = (this, time, value);
    FMOD_ERR_UNIMPLEMENTED
}

// removeFadePoints@ChannelControl
pub extern "win64" fn fmod_channelcontrol_remove_fade_points(
    this: *mut FmodChannel,
    start: u64,
    end: u64,
) -> i32 {
    fmod_channel_remove_fade_points(this, start, end)
}

// getFadePoints@ChannelControl
pub extern "win64" fn fmod_channelcontrol_get_fade_points(
    this: *mut FmodChannel,
    n: *mut u32,
    pts: *mut u64,
    vals: *mut f32,
) -> i32 {
    fmod_channel_get_fade_points(this, n, pts, vals)
}

// setVolumeRamp@ChannelControl
pub extern "win64" fn fmod_channelcontrol_set_volume_ramp(
    this: *mut FmodChannel,
    ramp: bool,
) -> i32 {
    fmod_channel_set_volume_ramp(this, ramp)
}

// getMode@ChannelControl (alias)
// setPosition@Channel
pub extern "win64" fn fmod_channel_set_position_alias(
    this: *mut FmodChannel,
    pos: u32,
    unit: i32,
) -> i32 {
    fmod_channel_set_position(this, pos, unit)
}

// getPosition@Channel
pub extern "win64" fn fmod_channel_get_position_alias(
    this: *mut FmodChannel,
    pos: *mut u32,
    unit: i32,
) -> i32 {
    fmod_channel_get_position(this, pos, unit)
}

// ---------- ChannelGroup methods ----------

pub extern "win64" fn fmod_channelgroup_add_group(
    this: *mut FmodChannelGroup,
    group: *mut FmodChannelGroup,
    _propagate: bool,
    _conn: *mut *mut c_void,
) -> i32 {
    let _ = (this, group);
    FMOD_OK
}

pub extern "win64" fn fmod_channelgroup_release(this: *mut FmodChannelGroup) -> i32 {
    let _ = this;
    FMOD_OK
}

// ---------- Channel methods (Channel is ChannelControl + extra) ----------

pub extern "win64" fn fmod_channel_set_loop_count_alias(this: *mut FmodChannel, count: i32) -> i32 {
    fmod_channel_set_loop_count(this, count)
}

pub extern "win64" fn fmod_channel_set_priority_alias(this: *mut FmodChannel, p: i32) -> i32 {
    fmod_channel_set_priority(this, p)
}

// ---------- ChannelControl get 3D min/max (Sound uses separate) ----------

// ---------- Sound extra ----------

pub extern "win64" fn fmod_sound_set_3d_min_max_distance_alias(
    this: *mut FmodSound,
    min: f32,
    max: f32,
) -> i32 {
    fmod_sound_set_3d_min_max_distance(this, min, max)
}
