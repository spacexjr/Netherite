import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import ghidra.app.decompiler.*;
public class FindXref extends GhidraScript {
    public void run() throws Exception {
        Address addr = currentProgram.getAddressFactory().getAddress("0x1528c10a0");
        println("=== xrefs to 0x1528c10a0 ===");
        // Use reference manager
        var refs = currentProgram.getReferenceManager().getReferencesTo(addr);
        int count = 0;
        for (var ref : refs) {
            println(ref.getFromAddress() + " -> " + ref.getToAddress() + " type=" + ref.getReferenceType());
            count++;
            if (count > 50) break;
        }
        println("total refs: " + count);
    }
}
