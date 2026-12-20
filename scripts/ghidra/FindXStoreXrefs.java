import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import java.util.*;

public class FindXStoreXrefs extends GhidraScript {
  public void run() throws Exception {
    println("XSTORE_XREFS_START");
    long[] targets = {
      0x14f82600eL, 0x14f8260eeL, 0x14f82619eL, 0x14f528136L,
      0x14f527649L, 0x14f529387L
    };
    ReferenceManager rm = currentProgram.getReferenceManager();
    FunctionManager fm = currentProgram.getFunctionManager();
    for (long t : targets) {
      Address a = currentProgram.getAddressFactory().getAddress("0x" + Long.toHexString(t));
      println("=== XREFS TO 0x" + Long.toHexString(t) + " ===");
      int count = 0;
      Set<String> funcs = new TreeSet<>();
      for (Reference ref : rm.getReferencesTo(a)) {
        Address from = ref.getFromAddress();
        Function f = fm.getFunctionContaining(from);
        String name = (f == null) ? "<none>" : f.getName() + " @ " + f.getEntryPoint();
        funcs.add(name);
        count++;
        if (count > 200) break;
      }
      for (String fn : funcs) println("  FUNC: " + fn);
      println("  total refs=" + count + " distinct funcs=" + funcs.size());
    }
    println("XSTORE_XREFS_END");
  }
}
