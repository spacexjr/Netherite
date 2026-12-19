import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;

public class FindCallers extends GhidraScript {
  public void run() throws Exception {
    println("SCRIPT_RAN_START");
    long target = 0x140076d50L;
    Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(target));
    ghidra.program.model.symbol.ReferenceManager rm = currentProgram.getReferenceManager();
    int count = 0;
    for (ghidra.program.model.symbol.Reference ref : rm.getReferencesTo(a)) {
      println("  FROM " + ref.getFromAddress() + " type=" + ref.getReferenceType());
      count++;
      if (count > 80) break;
    }
    println("  total=" + count);
    println("SCRIPT_RAN_END");
  }
}
