import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.symbol.*;
import java.util.*;

public class FindCallers extends GhidraScript {
  public void run() throws Exception {
    String a = getScriptArgs().length>0 ? getScriptArgs()[0] : "0x140075c10";
    Address addr = currentProgram.getAddressFactory().getAddress(a);
    ReferenceManager rm = currentProgram.getReferenceManager();
    FunctionManager fm = currentProgram.getFunctionManager();
    Set<String> funcs = new TreeSet<>();
    int count = 0;
    for (Reference ref : rm.getReferencesTo(addr)) {
      Address from = ref.getFromAddress();
      Function f = fm.getFunctionContaining(from);
      String name = (f == null) ? "<none> @ " + from : f.getName() + " @ " + f.getEntryPoint();
      funcs.add(name);
      count++;
      if (count > 500) break;
    }
    println("CALLERS of " + a + " (count=" + count + " distinct=" + funcs.size() + ")");
    for (String fn : funcs) println("  " + fn);
  }
}
