// provenance: reimplemented — evidence: Ghidra 12.1.4 ReferenceManager API
// Walks *incoming* references (callers) from the given addresses and
// decompiles the resulting functions. Used to find who calls a wrapper such as
// the XUser error builders at 0x14007a0a0.
//
// Usage: -postScript DecompileCallers.java <output.c> <max_functions> <max_depth> <addr> [addr...]
// @category Netherite

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.RefType;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayDeque;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Queue;
import java.util.Set;

public class DecompileCallers extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 4) {
            throw new IllegalArgumentException(
                "usage: DecompileCallers.java <output.c> <max_functions> <max_depth> <addr> [addr...]");
        }
        File outFile = new File(args[0]);
        int maxFunctions = Integer.parseInt(args[1]);
        int maxDepth = Integer.parseInt(args[2]);

        DecompInterface ifc = new DecompInterface();
        ifc.toggleCCode(true);
        ifc.toggleSyntaxTree(false);
        if (!ifc.openProgram(currentProgram)) {
            throw new IllegalStateException("decompiler could not open program: " + ifc.getLastMessage());
        }

        Set<Function> seen = new LinkedHashSet<>();
        Map<Function, Integer> depthOf = new LinkedHashMap<>();
        Queue<Object[]> work = new ArrayDeque<>();
        for (int i = 3; i < args.length; i++) {
            Address a = toAddr(args[i].trim());
            Function f = currentProgram.getFunctionManager().getFunctionAt(a);
            if (f == null) {
                f = currentProgram.getFunctionManager().getFunctionContaining(a);
            }
            if (f == null) {
                println("NETHERITE: no function at " + args[i]);
                continue;
            }
            if (seen.add(f)) {
                depthOf.put(f, 0);
                work.add(new Object[] { f, 0 });
            }
        }

        int done = 0;
        try (PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(outFile)))) {
            out.println("// target: " + currentProgram.getName());
            out.println("// roots: " + String.join(", ", java.util.Arrays.copyOfRange(args, 3, args.length)));
            out.println();
            while (!work.isEmpty() && done < maxFunctions) {
                monitor.checkCancelled();
                Object[] item = work.poll();
                Function f = (Function) item[0];
                int depth = (Integer) item[1];
                done++;

                out.println("// =========================================================");
                out.println("// depth " + depth + " | " + f.getName() + " @ " + f.getEntryPoint()
                    + " | size " + f.getBody().getNumAddresses());
                out.println("// =========================================================");
                DecompileResults res = ifc.decompileFunction(f, 180, monitor);
                if (res == null || !res.decompileCompleted()) {
                    out.println("// DECOMPILE FAILED: "
                        + (res == null ? "null result" : res.getErrorMessage()));
                } else {
                    out.println(res.getDecompiledFunction().getC());
                }
                out.println();

                if (depth >= maxDepth) {
                    continue;
                }

                // Collect callers of this function through its entry point.
                ReferenceIterator refs =
                    currentProgram.getReferenceManager().getReferencesTo(f.getEntryPoint());
                while (refs.hasNext()) {
                    Reference ref = refs.next();
                    if (ref.getReferenceType() != RefType.UNCONDITIONAL_CALL) {
                        continue;
                    }
                    Function caller = currentProgram.getFunctionManager()
                        .getFunctionContaining(ref.getFromAddress());
                    if (caller == null || !seen.add(caller)) {
                        continue;
                    }
                    out.println("// caller edge: " + ref.getFromAddress() + " in " + caller.getName()
                        + " -> " + f.getName());
                    depthOf.put(caller, depth + 1);
                    work.add(new Object[] { caller, depth + 1 });
                }
            }
            for (Map.Entry<Function, Integer> e : depthOf.entrySet()) {
                out.println("// seen: " + e.getKey().getEntryPoint() + " " + e.getKey().getName()
                    + " depth=" + e.getValue());
            }
        }
        println("NETHERITE: wrote " + outFile.getAbsolutePath() + " (" + done + " functions)");
    }
}
