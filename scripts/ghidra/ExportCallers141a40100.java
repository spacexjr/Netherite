import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
public class ExportCallers141a40100 extends GhidraScript {
  public void run() throws Exception {
    long target = 0x141a40100L;
    Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(target));
    ReferenceManager rm = currentProgram.getReferenceManager();
    for (Reference ref : rm.getReferencesTo(a)) {
      println("CALLER at " + ref.getFromAddress());
    }
  }
}
