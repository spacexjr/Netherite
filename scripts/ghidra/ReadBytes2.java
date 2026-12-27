import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
public class ReadBytes2 extends GhidraScript {
    public void run() throws Exception {
        // Read UNK_14efca470 (IID passed to factory method)
        Address addr = currentProgram.getAddressFactory().getAddress("0x14efca470");
        byte[] b = new byte[16];
        currentProgram.getMemory().getBytes(addr, b);
        StringBuilder sb = new StringBuilder();
        for (byte x : b) sb.append(String.format("%02x ", x & 0xff));
        println("BYTES at 0x14efca470: " + sb.toString());
        int d1 = (b[3]&0xff)<<24 | (b[2]&0xff)<<16 | (b[1]&0xff)<<8 | (b[0]&0xff);
        int d2 = (b[5]&0xff)<<8 | (b[4]&0xff);
        int d3 = (b[7]&0xff)<<8 | (b[6]&0xff);
        println(String.format("GUID: %08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x", d1, d2, d3, b[8]&0xff, b[9]&0xff, b[10]&0xff, b[11]&0xff, b[12]&0xff, b[13]&0xff, b[14]&0xff, b[15]&0xff));
        // Also read the string at UNK_14eec8130 (already know it's XUser IID)
    }
}
