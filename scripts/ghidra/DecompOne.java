import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.Function;
import ghidra.util.task.TaskMonitor;

public class DecompOne extends GhidraScript {
  public void run() throws Exception {
    println("SCRIPT_RAN_START");
    long target = 0x140076ec0L;
    Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(target));
    Function f = currentProgram.getFunctionManager().getFunctionContaining(a);
    if (f == null) {
      println("NO FUNCTION at " + a);
      println("SCRIPT_RAN_END");
      return;
    }
    println("FUNC: " + f.getName() + " entry=" + f.getEntryPoint());
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    DecompileResults res = di.decompileFunction(f, 120, TaskMonitor.DUMMY);
    if (res.getDecompiledFunction() != null) {
      println(res.getDecompiledFunction().getC());
    } else {
      println("DECOMPILE FAILED: " + res.getErrorMessage());
    }
    println("SCRIPT_RAN_END");
  }
}
