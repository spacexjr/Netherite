import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.app.decompiler.*;
public class Decomp3 extends GhidraScript {
    public void run() throws Exception {
        Address addr = currentProgram.getAddressFactory().getAddress("0x14009b7ac");
        Function f = currentProgram.getFunctionManager().getFunctionContaining(addr);
        println("=== func containing 0x14009b7ac: " + (f != null ? f.getName() + " @ " + f.getEntryPoint() : "null") + " ===");
        if (f != null) {
            DecompInterface di = new DecompInterface();
            di.openProgram(currentProgram);
            DecompileResults r = di.decompileFunction(f, 120, monitor);
            if (r.decompileCompleted()) println(r.getDecompiledFunction().getC());
            else println("FAILED: " + r.getErrorMessage());
        }
    }
}
