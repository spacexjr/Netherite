import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
public class NameFunc extends GhidraScript {
    public void run() throws Exception {
        String[] addrs = {"0x14007a4f0", "0x140078060", "0x140074fd0", "0x14eea6340"};
        for (String a : addrs) {
            Address addr = currentProgram.getAddressFactory().getAddress(a);
            Function f = currentProgram.getFunctionManager().getFunctionAt(addr);
            if (f == null) f = currentProgram.getFunctionManager().getFunctionContaining(addr);
            println(a + " -> " + (f != null ? f.getName() + " @ " + f.getEntryPoint() : "null"));
        }
    }
}
