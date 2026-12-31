import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.program.model.address.Address;
import ghidra.util.task.ConsoleTaskMonitor;

public class DecompInit extends GhidraScript {
    public void run() throws Exception {
        long[] targets = { 0x14007a7e0L, 0x14e967d20L, 0x1409bbc50L };
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        for (long t : targets) {
            Address addr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(t);
            println("=== FUNCTION 0x" + Long.toHexString(t) + " ===");
            DecompileResults res = decomp.decompileFunction(currentProgram.getFunctionManager().getFunctionAt(addr), 30, new ConsoleTaskMonitor());
            if (res != null && res.decompileCompleted()) {
                println(res.getDecompiledFunction().getC());
            } else {
                println("FAILED: " + (res != null ? res.getErrorMessage() : "null result"));
            }
            println("=== END 0x" + Long.toHexString(t) + " ===");
        }
        decomp.dispose();
    }
}
