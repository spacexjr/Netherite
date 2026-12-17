import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import java.util.*;

public class ExportXrefs extends GhidraScript {
  public void run() throws Exception {
    println("SCRIPT_RAN_START");
    long[] targets = {
      0x14e93671cL, 0x14e93697cL, 0x14e9368fcL,
      0x14e936a78L, 0x14e936b9cL, 0x14e936c18L,
      0x14e936da4L
    };
    ReferenceManager rm = currentProgram.getReferenceManager();
    for (long t : targets) {
      Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(t));
      println("=== XREFS TO " + Long.toHexString(t) + " ===");
      int count = 0;
      for (Reference ref : rm.getReferencesTo(a)) {
        println("  FROM " + ref.getFromAddress() + " (type=" + ref.getReferenceType() + ")");
        count++;
        if (count > 20) break;
      }
      println("  total=" + count);
    }
  }
}
