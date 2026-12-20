import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;

public class FindContainingFunc extends GhidraScript {
  public void run() throws Exception {
    String a = getScriptArgs().length>0 ? getScriptArgs()[0] : "0x140075cfb";
    Address addr = currentProgram.getAddressFactory().getAddress(a);
    Function f = currentProgram.getFunctionManager().getFunctionContaining(addr);
    if (f==null) { println("NO CONTAINING FUNC for " + a); return; }
    println("CONTAINING: " + f.getName() + " @ " + f.getEntryPoint() + " (size " + f.getBody().getNumAddresses() + ")");
    println("OFFSET from entry: " + (addr.getOffset() - f.getEntryPoint().getOffset()));
  }
}
