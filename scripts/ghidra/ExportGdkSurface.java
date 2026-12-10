// provenance: reimplemented — evidence: Ghidra 12.1.4 API
// Single-pass GDK/Xbox surface export for Minecraft.Windows.exe.
//
// Finds every defined string containing one of the GDK tokens and resolves
// direct and one-hop-indirect references to it, mapping each reference to the
// containing function. This is what confirms whether the GDK runtime is
// statically linked into the executable (see docs/phase2-analysis.md).
//
// Usage: -postScript ExportGdkSurface.java <output.tsv>
// @category Netherite

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.Listing;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceManager;

import java.io.BufferedWriter;
import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayDeque;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Queue;
import java.util.Set;

public class ExportGdkSurface extends GhidraScript {
    // Tokens from the deep byte scan (analysis/reports/gdk-surface.md).
    private static final String[] TOKENS = {
        "XGameRuntime", "xgameruntime.dll", "gameruntime",
        "XTaskQueue", "XUser", "XStore", "XGameSave",
        "XNetworking", "XGameInvite", "GameInput", "Xbl", "Xal", "PlayFab",
        "XalInitialize", "XblInitialize"
    };

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File outFile = args.length > 0
            ? new File(args[0])
            : new File(System.getProperty("user.dir"), "exe-gdk-surface.tsv");

        Listing listing = currentProgram.getListing();
        ReferenceManager refs = currentProgram.getReferenceManager();
        Map<String, Integer> tokenStrings = new LinkedHashMap<>();
        Map<String, Integer> tokenRefs = new LinkedHashMap<>();
        for (String t : TOKENS) {
            tokenStrings.put(t, 0);
            tokenRefs.put(t, 0);
        }

        try (PrintWriter out = new PrintWriter(new BufferedWriter(new FileWriter(outFile)))) {
            out.println("token\tstring_address\tkind\tvalue\treferenced_from\tfunction_entry\tfunction_name\tref_type\tinstruction");

            DataIterator it = listing.getDefinedData(true);
            while (it.hasNext()) {
                monitor.checkCancelled();
                Data data = it.next();
                if (!data.hasStringValue()) {
                    continue;
                }
                Object value = data.getValue();
                if (!(value instanceof String s)) {
                    continue;
                }
                String token = firstToken(s);
                if (token == null) {
                    continue;
                }
                tokenStrings.merge(token, 1, Integer::sum);
                Address strAddr = data.getAddress();
                out.printf("%s\t%s\t%s\t%s\t\t\t\t\t%n",
                    token, strAddr, data.getDataType().getName(), sanitize(s));

                // Direct references, plus one hop through pointer/table data.
                Queue<Address> toVisit = new ArrayDeque<>();
                Queue<Integer> depths = new ArrayDeque<>();
                toVisit.add(strAddr);
                depths.add(0);
                Set<Address> seen = new java.util.HashSet<>();
                seen.add(strAddr);
                int visited = 0;
                while (!toVisit.isEmpty() && visited++ < 300) {
                    Address current = toVisit.poll();
                    int depth = depths.poll();
                    for (Reference ref : refs.getReferencesTo(current)) {
                        Address from = ref.getFromAddress();
                        Instruction insn = listing.getInstructionAt(from);
                        if (insn != null) {
                            tokenRefs.merge(token, 1, Integer::sum);
                            Function f = currentProgram.getFunctionManager().getFunctionContaining(from);
                            out.printf("%s\t%s\tstring\t%s\t%s\t%s\t%s\t%s\t%s%n",
                                token, strAddr, sanitize(s), from,
                                f == null ? "" : f.getEntryPoint(),
                                f == null ? "" : sanitize(f.getName()),
                                ref.getReferenceType(), sanitize(insn.toString()));
                        } else if (depth < 3 && seen.add(from)) {
                            toVisit.add(from);
                            depths.add(depth + 1);
                        }
                    }
                }
            }
        }

        println("NETHERITE_GDK_BEGIN");
        StringBuilder sb = new StringBuilder();
        for (String t : TOKENS) {
            sb.append(t).append('\t')
              .append(tokenStrings.get(t)).append('\t')
              .append(tokenRefs.get(t)).append('\n');
        }
        print(sb.toString());
        println("NETHERITE_GDK_END");
        println("NETHERITE: wrote " + outFile.getAbsolutePath());
    }

    private String firstToken(String s) {
        for (String t : TOKENS) {
            if (s.contains(t)) {
                return t;
            }
        }
        return null;
    }

    private String sanitize(String s) {
        if (s == null) {
            return "";
        }
        String v = s.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ');
        return v.length() > 400 ? v.substring(0, 400) : v;
    }
}
