import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;

public class FindFunc extends GhidraScript {
  public void run() throws Exception {
    String addr = getScriptArgs().length > 0 ? getScriptArgs()[0] : "0x140075aad";
    Address a = currentProgram.getAddressFactory().getAddress(addr);
    Function f = currentProgram.getFunctionManager().getFunctionContaining(a);
    if (f == null) { println("NO FUNC containing " + addr); return; }
    println("CONTAINING=" + f.getName() + " @ " + f.getEntryPoint() + " (size=" + f.getBody().getNumAddresses() + ")");
  }
}
