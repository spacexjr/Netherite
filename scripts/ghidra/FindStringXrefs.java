import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import java.util.*;

public class FindStringXrefs extends GhidraScript {
  public void run() throws Exception {
    println("SCRIPT_RAN_START");
    long[] targets = { 0x14f53079eL, 0x14f850ef0L };
    ReferenceManager rm = currentProgram.getReferenceManager();
    for (long t : targets) {
      Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(t));
      println("=== XREFS TO " + Long.toHexString(t) + " ===");
      int count = 0;
      for (Reference ref : rm.getReferencesTo(a)) {
        println("  FROM " + ref.getFromAddress() + " (type=" + ref.getReferenceType() + ")");
        count++;
        if (count > 50) break;
      }
      println("  total=" + count);
    }
    println("SCRIPT_RAN_END");
  }
}
