import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import java.util.*;
public class ExportCallers extends GhidraScript {
  public void run() throws Exception {
    long target = 0x1403b1130L;
    Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(target));
    ReferenceManager rm = currentProgram.getReferenceManager();
    for (Reference ref : rm.getReferencesTo(a)) {
      println("CALLER at " + ref.getFromAddress());
    }
  }
}
