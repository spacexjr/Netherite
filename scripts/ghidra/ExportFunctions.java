// Export function inventory for the Netherite analysis pipeline.
// Run with:
//   analyzeHeadless <project> netherite -import <pe> \
//     -scriptPath scripts/ghidra -postScript ExportFunctions.java
//
// provenance: reimplemented (Ghidra API usage), not recovered from the target.

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;

public class ExportFunctions extends GhidraScript {
    @Override
    public void run() throws Exception {
        String dir = System.getenv("NETHERITE_OUT");
        if (dir == null || dir.isEmpty()) {
            dir = "analysis/functions";
        }
        File outDir = new File(dir);
        if (!outDir.exists() && !outDir.mkdirs()) {
            throw new RuntimeException("cannot create " + outDir.getAbsolutePath());
        }

        String programName = currentProgram.getName();
        File out = new File(outDir, programName + ".functions.csv");
        try (BufferedWriter w = new BufferedWriter(new FileWriter(out))) {
            w.write("entry,name,namespace,size,external,thunk,no_return\n");
            FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
            while (it.hasNext() && !monitor.isCancelled()) {
                Function f = it.next();
                Address entry = f.getEntryPoint();
                w.write(csv(entry.toString()));
                w.write("," + csv(f.getName()));
                w.write("," + csv(f.getParentNamespace().getName(true)));
                w.write("," + f.getBody().getNumAddresses());
                w.write("," + f.isExternal());
                w.write("," + f.isThunk());
                w.write("," + f.hasNoReturn());
                w.write("\n");
            }
        }
        println("netherite: wrote " + out.getAbsolutePath());
    }

    private static String csv(String s) {
        if (s == null) {
            return "";
        }
        boolean quote = s.contains(",") || s.contains("\"") || s.contains("\n");
        String v = s.replace("\"", "\"\"");
        return quote ? "\"" + v + "\"" : v;
    }
}
