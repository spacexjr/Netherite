import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
public class XrefAddr3 extends GhidraScript {
    public void run() throws Exception {
        Address a = toAddr("0x1400a0c83");
        println("XREFS to 0x1400a0c83:");
        for (var r : currentProgram.getReferenceManager().getReferencesTo(a)) {
            println("  from " + r.getFromAddress() + " type=" + r.getReferenceType());
        }
        // also check 0xa0c60
        Address b = toAddr("0x1400a0c60");
        println("XREFS to 0x1400a0c60:");
        for (var r : currentProgram.getReferenceManager().getReferencesTo(b)) {
            println("  from " + r.getFromAddress() + " type=" + r.getReferenceType());
        }
    }
}
