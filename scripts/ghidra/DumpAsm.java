import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.*;
import ghidra.program.model.address.*;
import java.io.*;
public class DumpAsm extends GhidraScript {
  public void run() throws Exception {
    String addr = getScriptArgs()[0];
    String outPath = getScriptArgs()[1];
    Address a = currentProgram.getAddressFactory().getAddress(addr);
    Function f = currentProgram.getFunctionManager().getFunctionAt(a);
    if (f == null) f = currentProgram.getFunctionManager().getFunctionContaining(a);
    BufferedWriter w = new BufferedWriter(new FileWriter(outPath));
    InstructionIterator it = currentProgram.getListing().getInstructions(f.getBody(), true);
    while (it.hasNext()) {
      Instruction ins = it.next();
      w.write(String.format("0x%s: %s%n", ins.getAddress(), ins));
      w.newLine();
    }
    w.close();
    println("WROTE " + outPath + " func=" + f.getName());
  }
}
