// provenance: reimplemented — evidence: Ghidra 12.1.4 API
// Disables the expensive auto-analyzers that made a full pass over the 323 MB
// Minecraft.Windows.exe exceed the memory/time budget (see
// docs/phase2-analysis.md §4). Runs as a Ghidra headless *pre*-script, i.e.
// before auto-analysis starts.
//
// Kept enabled on purpose: "Windows x86 PE Exception Handling" (creates the
// functions from .pdata), "ASCII Strings", "Reference", "External Entry
// References", "Disassemble Entry Points", "Call-Fixup Installer",
// "Non-Returning Functions - Known", "Condense Filler Bytes".
// @category Netherite

import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Program;

import java.util.Map;

public class DisableAnalyzers extends GhidraScript {
    private static final String[] DISABLED = {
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

    @Override
    public void run() throws Exception {
        Program program = currentProgram;
        Map<String, String> options = getCurrentAnalysisOptionsAndValues(program);
        int applied = 0;
        for (String name : DISABLED) {
            if (!options.containsKey(name)) {
                println("NETHERITE: analyzer option not present, skipped: " + name);
                continue;
            }
            setAnalysisOption(program, name, "false");
            applied++;
        }
        println("NETHERITE: disabled " + applied + " analyzer option(s)");
    }
}
