import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import java.io.*;

public class DecompCallbacks extends GhidraScript {
  public void run() throws Exception {
    String outPath = "/tmp/callbacks.txt";
    BufferedWriter w = new BufferedWriter(new FileWriter(outPath));
    String[] targets = {
      "0x1400739d0", "0x140073af0", "0x140073c10",
      "0x140073d30", "0x140073e50", "0x140073f70"
    };
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    for (String s : targets) {
      w.write("=== DECOMP " + s + " ===\n");
      Address a = currentProgram.getAddressFactory().getAddress(s);
      Function f = currentProgram.getFunctionManager().getFunctionAt(a);
      if (f == null) f = currentProgram.getFunctionManager().getFunctionContaining(a);
      if (f == null) { w.write("NO FUNC\n\n"); continue; }
      w.write("FUNC=" + f.getName() + " @ " + f.getEntryPoint() + " size=" + f.getBody().getNumAddresses() + "\n");
      DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
      if (r.decompileCompleted()) {
        DecompiledFunction df = r.getDecompiledFunction();
        if (df != null) w.write(df.getC() + "\n"); else w.write(r.toString() + "\n");
      } else {
        w.write("DECOMP FAILED: " + r.getErrorMessage() + "\n");
      }
      w.write("\n");
    }
    w.close();
    println("WROTE " + outPath);
  }
}
