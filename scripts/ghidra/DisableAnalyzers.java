import ghidra.app.script.GhidraScript;
import ghidra.app.plugin.core.analysis.AutoAnalysisManager;

public class DisableAnalyzers extends GhidraScript {
    public void run() throws Exception {
        String[] disabled = {
            "Aggressive Instruction Finder",
            "Apply Data Archives",
            "Call Convention ID",
            "Create Address Tables",
            "Data Reference",
            "Decompiler Parameter ID",
            "Decompiler Switch Analysis",
            "Demangler Microsoft",
            "Embedded Media",
            "Function ID",
            "Non-Returning Functions - Discovered",
            "Scalar Operand References",
            "Shared Return Calls",
            "Stack",
            "Subroutine References",
            "Windows x86 PE RTTI Analyzer",
            "WindowsPE x86 Propagate External Parameters",
            "WindowsResourceReference",
            "x86 Constant Reference Analyzer"
        };
        AutoAnalysisManager mgr = AutoAnalysisManager.getAnalysisManager(currentProgram);
        for (String name : disabled) {
            try {
                mgr.setAnalyzerEnabled(name, false, true);
                println("disabled analyzer: " + name);
            } catch (Exception e1) {
                try {
                    mgr.setAnalyzerEnabled(name, false);
                    println("disabled analyzer: " + name);
                } catch (Exception e2) {
                    println("could not disable: " + name + " -> " + e2.getMessage());
                }
            }
        }
    }
}
