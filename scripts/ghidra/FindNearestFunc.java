import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.*;
import ghidra.program.model.listing.*;
import java.util.*;

public class FindNearestFunc extends GhidraScript {
  public void run() throws Exception {
    long target = 0x14e933a50L;
    FunctionManager fm = currentProgram.getFunctionManager();
    FunctionIterator it = fm.getFunctions(true);
    Function best = null;
    while (it.hasNext()) {
      Function f = it.next();
      long ep = f.getEntryPoint().getOffset();
      if (ep <= target) {
        if (best == null || ep > best.getEntryPoint().getOffset()) best = f;
      }
    }
    if (best != null) {
      println("NEAREST: " + best.getName() + " @ " + best.getEntryPoint() + " (target offset " + (target - best.getEntryPoint().getOffset()) + ")");
    } else println("NONE");
  }
}
