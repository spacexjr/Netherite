import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
public class FindCallers2 extends GhidraScript {
  public void run() throws Exception {
    String a = getScriptArgs()[0];
    Address addr = currentProgram.getAddressFactory().getAddress(a);
    Function f = currentProgram.getFunctionManager().getFunctionAt(addr);
    if (f == null) { println("NO FUNC at " + a); return; }
    println("CALLERS of " + f.getName() + " @ " + f.getEntryPoint());
    int count = 0;
    // Use reference manager instead
    ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(f.getEntryPoint());
    while (it.hasNext()) {
      Reference r = it.next();
      Function caller = currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress());
      if (caller != null) {
        println("  caller: " + caller.getName() + " @ " + caller.getEntryPoint() + " (ref at " + r.getFromAddress() + ")");
        count++;
      }
    }
    println("total callers: " + count);
  }
}
