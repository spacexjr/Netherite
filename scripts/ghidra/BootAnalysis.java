import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.*;
import ghidra.util.task.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import java.io.*;

public class BootAnalysis extends GhidraScript {
  public void run() throws Exception {
    String outPath = "/tmp/boot_analysis.txt";
    BufferedWriter w = new BufferedWriter(new FileWriter(outPath));
    w.write("=== BOOT ANALYSIS ===\n\n");

    // Xrefs to null slots
    String[] slots = {"0x14f9a8c48", "0x14f99ff70", "0x1528c0c90", "0x1528c0cb0"};
    for (String s : slots) {
      w.write("=== XREFS to " + s + " ===\n");
      Address addr = currentProgram.getAddressFactory().getAddress(s);
      ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(addr);
      int count = 0;
      while (it.hasNext()) {
        Reference r = it.next();
        count++;
        w.write("  from " + r.getFromAddress() + " type=" + r.getReferenceType() + "\n");
        Function f = currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress());
        if (f != null) w.write("    in " + f.getName() + " @ " + f.getEntryPoint() + "\n");
      }
      w.write("  total: " + count + "\n\n");
    }

    // Decomp init functions
    String[] inits = {"0x140073940", "0x140073a60", "0x140073b80", "0x140073ca0", "0x140073dc0", "0x140073ee0"};
    DecompInterface di = new DecompInterface();
    di.openProgram(currentProgram);
    for (String s : inits) {
      w.write("=== DECOMP " + s + " ===\n");
      Address a = currentProgram.getAddressFactory().getAddress(s);
      Function f = currentProgram.getFunctionManager().getFunctionAt(a);
      if (f == null) {
        f = currentProgram.getFunctionManager().getFunctionContaining(a);
      }
      if (f == null) {
        w.write("NO FUNC\n\n");
        continue;
      }
      w.write("FUNC=" + f.getName() + " @ " + f.getEntryPoint() + " size=" + f.getBody().getNumAddresses() + "\n");
      DecompileResults r = di.decompileFunction(f, 300, new TaskMonitorAdapter());
      if (r.decompileCompleted()) {
        DecompiledFunction df = r.getDecompiledFunction();
        if (df != null) w.write(df.getC() + "\n");
        else w.write(r.toString() + "\n");
      } else {
        w.write("DECOMP FAILED: " + r.getErrorMessage() + "\n");
      }
      w.write("\n");
    }

    w.close();
    println("WROTE " + outPath);
  }
}