// provenance: reimplemented — evidence: Ghidra 12.1.4 API (AutoAnalysisManager#getAnalyzer)
// Lists, for the current program, which analysis option names are registered
// analyzers (accepted by REA_GHIDRA_DISABLED_ANALYZERS) versus option-only
// groups (which the same env var rejects).
// @category Netherite

import ghidra.app.plugin.core.analysis.AutoAnalysisManager;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Program;

import java.util.Map;

public class ListAnalyzers extends GhidraScript {
    @Override
    public void run() throws Exception {
        Program program = currentProgram;
        AutoAnalysisManager manager = AutoAnalysisManager.getAnalysisManager(program);
        Map<String, String> options = getCurrentAnalysisOptionsAndValues(program);

        StringBuilder analyzers = new StringBuilder();
        StringBuilder groups = new StringBuilder();
        for (String name : options.keySet().stream().sorted().toList()) {
            if (manager.getAnalyzer(name) != null) {
                analyzers.append(name).append('\n');
            } else {
                groups.append(name).append('\n');
            }
        }

        println("NETHERITE_ANALYZERS_BEGIN");
        print(analyzers.toString());
        println("NETHERITE_ANALYZERS_END");
        println("NETHERITE_GROUPS_BEGIN");
        print(groups.toString());
        println("NETHERITE_GROUPS_END");
    }
}
