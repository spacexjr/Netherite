import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

public class DecompContaining extends GhidraScript {
  public void run() throws Exception {
    String addr = getScriptArgs().length > 0 ? getScriptArgs()[0] : "0x140441941";
    Address a = currentProgram.getAddressFactory().getAddress(addr);
    Function f = currentProgram.getFunctionManager().getFunctionContaining(a);
    if (f == null) { println("NO FUNC containing " + addr); return; }
    println("FUNC=" + f.getName() + " @ " + f.getEntryPoint() + " size=" + f.getBody().getNumAddresses());
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
    if (r.decompileCompleted()) {
      DecompiledFunction df = r.getDecompiledFunction();
      if (df != null) println(df.getC()); else println(r.toString());
    } else println("DECOMP FAILED: " + r.getErrorMessage());
  }
}
