import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
public class XrefAddr2 extends GhidraScript {
  public void run() throws Exception {
    String a = getScriptArgs()[0];
    Address addr = currentProgram.getAddressFactory().getAddress(a);
    ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(addr);
    int count = 0;
    while (it.hasNext()) {
      Reference r = it.next();
      count++;
      println("  " + r.getFromAddress() + " type=" + r.getReferenceType() + " in " + 
        (currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress()) != null ? 
         currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress()).getName() : "?"));
    }
    println("total refs: " + count);
  }
}
