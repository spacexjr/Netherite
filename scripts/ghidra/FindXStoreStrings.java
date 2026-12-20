import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.mem.*;
import java.util.*;

public class FindXStoreStrings extends GhidraScript {
  public void run() throws Exception {
    println("XSTORE_STRINGS_START");
    Listing listing = currentProgram.getListing();
    Memory mem = currentProgram.getMemory();
    ReferenceManager rm = currentProgram.getReferenceManager();
    FunctionManager fm = currentProgram.getFunctionManager();
    DataIterator it = listing.getDefinedData(true);
    int found = 0;
    while (it.hasNext()) {
      Data d = it.next();
      if (!d.hasStringValue()) continue;
      String v = d.getValue() == null ? null : d.getValue().toString();
      if (v == null) continue;
      if (!v.contains("OneStore") && !v.contains("XStoreContext")) continue;
      found++;
      Address a = d.getAddress();
      // collect xref functions
      Set<String> funcs = new TreeSet<>();
      int rc = 0;
      for (Reference ref : rm.getReferencesTo(a)) {
        Address from = ref.getFromAddress();
        Function f = fm.getFunctionContaining(from);
        String name = (f == null) ? "<none>" : f.getName() + " @ " + f.getEntryPoint();
        funcs.add(name);
        rc++;
        if (rc > 100) break;
      }
      println("STR @ " + a + " : " + v.substring(0, Math.min(v.length(), 120)));
      println("   refs=" + rc + " funcs=" + funcs.size());
      for (String fn : funcs) println("     FUNC: " + fn);
      if (found > 60) break;
    }
    println("total strings found=" + found);
    println("XSTORE_STRINGS_END");
  }
}
