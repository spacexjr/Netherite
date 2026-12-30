import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

import java.io.BufferedWriter;
import java.io.FileWriter;

public class Decomp0x140099a75 extends GhidraScript {
  public void run() throws Exception {
    String[] addrs = {"0x140099a75", "0x140099a00", "0x140099b00"};
    BufferedWriter w = new BufferedWriter(new FileWriter("/tmp/decomp_0x140099a75.txt"));
    for (String addr : addrs) {
      Address a = currentProgram.getAddressFactory().getAddress(addr);
      Function f = currentProgram.getFunctionManager().getFunctionAt(a);
      if (f == null) {
        f = currentProgram.getFunctionManager().getFunctionContaining(a);
      }
      w.write("=== " + addr + " ===\n");
      if (f == null) { w.write("NO FUNC\n"); continue; }
      w.write("FUNC=" + f.getName() + " @ " + f.getEntryPoint() + " size=" + f.getBody().getNumAddresses() + "\n");
      DecompInterface di = new DecompInterface();
      di.openProgram(currentProgram);
      DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
      if (r.decompileCompleted()) {
        DecompiledFunction df = r.getDecompiledFunction();
        if (df != null) w.write(df.getC() + "\n"); else w.write(r.toString() + "\n");
      } else {
        w.write("DECOMP FAILED: " + r.getErrorMessage() + "\n");
      }
      di.dispose();
    }
    w.close();
    println("WROTE");
  }
}