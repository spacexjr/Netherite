import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.app.decompiler.*;
public class Decomp2 extends GhidraScript {
    public void run() throws Exception {
        String[] addrs = {"0x14e9365ac", "0x14e936794", "0x14e93662c"};
        for (String a : addrs) {
            Address addr = currentProgram.getAddressFactory().getAddress(a);
            Function f = currentProgram.getFunctionManager().getFunctionAt(addr);
            if (f == null) f = currentProgram.getFunctionManager().getFunctionContaining(addr);
            println("=== " + a + " " + (f != null ? f.getName() : "null") + " ===");
            if (f != null) {
                DecompInterface di = new DecompInterface();
                di.openProgram(currentProgram);
                DecompileResults r = di.decompileFunction(f, 120, monitor);
                if (r.decompileCompleted()) println(r.getDecompiledFunction().getC());
                else println("FAILED: " + r.getErrorMessage());
            }
        }
    }
}
