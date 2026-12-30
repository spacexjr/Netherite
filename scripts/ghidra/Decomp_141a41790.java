import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
public class Decomp_141a41790 extends GhidraScript {
  public void run() throws Exception {
    Address a = currentProgram.getAddressFactory().getAddress("0x141a41790");
    Function f = currentProgram.getFunctionManager().getFunctionAt(a);
    if (f == null) { println("NO FUNC"); return; }
    println("FUNC=" + f.getName());
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
    if (r.decompileCompleted()) {
      DecompiledFunction df = r.getDecompiledFunction();
      if (df != null) println(df.getC()); else println(r.toString());
    } else println("DECOMP FAILED: " + r.getErrorMessage());
  }
}
