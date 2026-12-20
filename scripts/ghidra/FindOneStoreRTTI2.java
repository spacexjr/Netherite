import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.symbol.*;
import ghidra.program.model.listing.*;
import ghidra.program.model.mem.*;
import java.util.*;

public class FindOneStoreRTTI2 extends GhidraScript {
  public void run() throws Exception {
    println("RTTI2_START");
    Listing listing = currentProgram.getListing();
    ReferenceManager rm = currentProgram.getReferenceManager();
    DataIterator it = listing.getDefinedData(true);
    int found = 0;
    while (it.hasNext()) {
      Data d = it.next();
      if (!d.hasStringValue()) continue;
      String v = d.getValue() == null ? null : d.getValue().toString();
      if (v == null) continue;
      if (!v.contains("OneStore")) continue;
      // RTTI class names are short and start with .?AV or .?AU
      if (v.length() > 80) continue;
      found++;
      Address a = d.getAddress();
      println("CAND @ " + a + " len=" + v.length() + " : " + v);
      int rc = 0;
      Set<String> refs = new TreeSet<>();
      for (Reference ref : rm.getReferencesTo(a)) {
        refs.add(ref.getFromAddress().toString());
        rc++;
        if (rc > 50) break;
      }
      println("   refs=" + rc);
      for (String r : refs) println("     REF: " + r);
    }
    println("total=" + found);
    println("RTTI2_END");
  }
}
