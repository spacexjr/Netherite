import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.mem.*;
import ghidra.program.model.data.*;
import java.util.*;

public class FindOneStoreRTTI extends GhidraScript {
  public void run() throws Exception {
    println("RTTI_START");
    Listing listing = currentProgram.getListing();
    Memory mem = currentProgram.getMemory();
    ReferenceManager rm = currentProgram.getReferenceManager();
    DataIterator it = listing.getDefinedData(true);
    int found = 0;
    while (it.hasNext()) {
      Data d = it.next();
      if (!d.hasStringValue()) continue;
      String v = d.getValue() == null ? null : d.getValue().toString();
      if (v == null) continue;
      if (!v.contains("OneStore")) continue;
      if (!v.contains("@@")) continue;
      found++;
      Address a = d.getAddress();
      println("RTTI_NAME @ " + a + " : " + v);
      // refs to this string
      int rc = 0;
      Set<String> refs = new TreeSet<>();
      for (Reference ref : rm.getReferencesTo(a)) {
        Address from = ref.getFromAddress();
        refs.add(from.toString());
        rc++;
        if (rc > 50) break;
      }
      println("   refs=" + rc);
      for (String r : refs) println("     REF: " + r);
    }
    println("total rtti names found=" + found);
    println("RTTI_END");
  }
}
