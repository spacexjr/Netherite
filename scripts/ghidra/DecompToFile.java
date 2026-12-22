import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;

public class DecompToFile extends GhidraScript {
  public void run() throws Exception {
    String addr = getScriptArgs().length > 0 ? getScriptArgs()[0] : "0x14eea61cc";
    String outPath = getScriptArgs().length > 1 ? getScriptArgs()[1] : "/tmp/decomp.txt";
    Address a = currentProgram.getAddressFactory().getAddress(addr);
    Function f = currentProgram.getFunctionManager().getFunctionAt(a);
    if (f == null) {
      println("NO FUNC at " + addr);
      // Try containing function
      f = currentProgram.getFunctionManager().getFunctionContaining(a);
      if (f == null) { println("NO CONTAINING FUNC"); return; }
    }
    println("FUNC=" + f.getName() + " @ " + f.getEntryPoint());
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
    BufferedWriter w = new BufferedWriter(new FileWriter(outPath));
    if (r.decompileCompleted()) {
      DecompiledFunction df = r.getDecompiledFunction();
      if (df != null) {
        w.write(df.getC());
      } else {
        w.write(r.toString());
      }
    } else {
      w.write("DECOMP FAILED: " + r.getErrorMessage());
    }
    w.close();
    println("WROTE " + outPath);
  }
}
