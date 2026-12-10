// provenance: reimplemented — evidence: Ghidra 12.1.4 API
// Decompiles a bounded call tree starting at the given addresses. Used to
// follow the PE entry point (0xeea6340 -> 0xeea61cc) into the CRT startup and
// the game bootstrap without decompiling the whole 323 MB executable.
//
// Usage: -postScript DecompileTree.java <output.c> <max_functions> <max_depth> <addr> [addr...]
// @category Netherite

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;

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

public class DecompileTree extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 4) {
            throw new IllegalArgumentException(
                "usage: DecompileTree.java <output.c> <max_functions> <max_depth> <addr> [addr...]");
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

        Map<Function, Integer> queue = new LinkedHashMap<>();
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
            if (!queue.containsKey(f)) {
                queue.put(f, 0);
                work.add(new Object[] { f, 0 });
            }
        }

        int done = 0;
        try (PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(outFile)))) {
            out.println("// target: " + currentProgram.getName());
            out.println("// call tree roots: " + String.join(", ", java.util.Arrays.copyOfRange(args, 3, args.length)));
            out.println();
            while (!work.isEmpty() && done < maxFunctions) {
                monitor.checkCancelled();
                Object[] item = work.poll();
                Function f = (Function) item[0];
                int depth = (Integer) item[1];
                Out:
                {
                    out.println("// =========================================================");
                    out.println("// depth " + depth + " | " + f.getName() + " @ " + f.getEntryPoint()
                        + " | size " + f.getBody().getNumAddresses());
                    out.println("// =========================================================");
                    DecompileResults res = ifc.decompileFunction(f, 240, monitor);
                    if (res == null || !res.decompileCompleted()) {
                        out.println("// DECOMPILE FAILED: "
                            + (res == null ? "null result" : res.getErrorMessage()));
                    } else {
                        out.println(res.getDecompiledFunction().getC());
                    }
                    out.println();
                    done++;
                }

                if (depth >= maxDepth) {
                    continue;
                }
                Set<Function> callees = new LinkedHashSet<>();
                for (Instruction insn : currentProgram.getListing().getInstructions(f.getBody(), true)) {
                    if (!insn.getFlowType().isCall()) {
                        continue;
                    }
                    for (Address target : insn.getFlows()) {
                        Function callee = currentProgram.getFunctionManager().getFunctionAt(target);
                        if (callee == null) {
                            callee = currentProgram.getFunctionManager().getFunctionContaining(target);
                        }
                        if (callee != null && !queue.containsKey(callee)) {
                            callees.add(callee);
                        }
                    }
                }
                for (Function callee : callees) {
                    queue.put(callee, depth + 1);
                    work.add(new Object[] { callee, depth + 1 });
                    if (queue.size() >= maxFunctions) {
                        break;
                    }
                }
            }
        } finally {
            ifc.dispose();
        }
        println("NETHERITE: decompiled " + done + " function(s), wrote " + outFile.getAbsolutePath());
    }
}
