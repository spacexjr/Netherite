// provenance: reimplemented — evidence: Ghidra 12.1.4 DecompInterface API
// Decompiles the functions selected for the GDK static-link investigation
// (see analysis/reports/exe-gdk-surface.tsv) and writes C-like pseudocode.
//
// Usage: -postScript DecompileAt.java <output.c> <addr> [addr...]
// @category Netherite

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

public class DecompileAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            throw new IllegalArgumentException("usage: DecompileAt.java <output.c> <addr> [addr...]");
        }
        File outFile = new File(args[0]);

        DecompInterface ifc = new DecompInterface();
        ifc.toggleCCode(true);
        ifc.toggleSyntaxTree(false);
        if (!ifc.openProgram(currentProgram)) {
            throw new IllegalStateException("decompiler could not open program: " + ifc.getLastMessage());
        }

        try (PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(outFile)))) {
            out.println("// target: " + currentProgram.getName());
            out.println("// sha256: " + currentProgram.getExecutableSHA256());
            out.println();
            for (int i = 1; i < args.length; i++) {
                monitor.checkCancelled();
                String spec = args[i].trim();
                Address addr = toAddr(spec);
                Function f = currentProgram.getFunctionManager().getFunctionAt(addr);
                if (f == null) {
                    f = currentProgram.getFunctionManager().getFunctionContaining(addr);
                }
                out.println("// =========================================================");
                out.println("// request: " + spec);
                if (f == null) {
                    out.println("// no function at or containing " + spec);
                    out.println();
                    continue;
                }
                out.println("// function: " + f.getName() + " @ " + f.getEntryPoint()
                    + " (body " + f.getBody().getMinAddress() + ".." + f.getBody().getMaxAddress() + ")");
                out.println("// =========================================================");
                DecompileResults res = ifc.decompileFunction(f, 180, monitor);
                if (res == null || !res.decompileCompleted()) {
                    out.println("// DECOMPILE FAILED: "
                        + (res == null ? "null result" : res.getErrorMessage()));
                } else {
                    out.println(res.getDecompiledFunction().getC());
                }
                out.println();
            }
        } finally {
            ifc.dispose();
        }
        println("NETHERITE: wrote " + outFile.getAbsolutePath());
    }
}
