import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
public class XrefAddr extends GhidraScript {
  public void run() throws Exception {
    String a = getScriptArgs()[0];
    Address addr = currentProgram.getAddressFactory().getAddress(a);
    ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(addr);
    int count = 0;
    while (it.hasNext()) {
      Reference r = it.next();
      count++;
      println("  from " + r.getFromAddress() + " type=" + r.getReferenceType());
      Function f = currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress());
      if (f != null) println("    in " + f.getName() + " @ " + f.getEntryPoint());
    }
    println("XREFS to " + a + ": " + count);
  }
}
