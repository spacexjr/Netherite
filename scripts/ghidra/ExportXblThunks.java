// Export the Xbl*/GDK thunk table from the statically linked
// Microsoft.Xbox.Services.C.Thunks code inside Minecraft.Windows.exe.
//
// For every direct caller of the QueryApiImpl dispatcher
// (FUN_14e9365ac) the script records:
//   - the containing thunk function
//   - the IID pointer passed as an argument (and its 16 GUID bytes)
//   - the vtable slot invoked right after the QueryApiImpl call
//
// Output is TSV: thunk_func, call_site, iid_addr, iid_guid, method_slot, note
//
// provenance: recovered — evidence: analysis/reports/exe-runtime-cluster.c,
//             analysis/reports/exe-gdk-decompilation.md §9
//@category Netherite

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.Listing;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceIterator;
import ghidra.program.model.symbol.RefType;
import ghidra.program.model.scalar.Scalar;
import java.io.PrintWriter;
import java.util.*;

public class ExportXblThunks extends GhidraScript {

    private static final long DISPATCHER = 0x14e9365acL;

    private static String guid(Address a) {
        try {
            byte[] b = new byte[16];
            for (int i = 0; i < 16; i++) {
                b[i] = getByte(a.add(i));
            }
            return String.format("%02X%02X%02X%02X-%02X%02X-%02X%02X-%02X%02X-%02X%02X%02X%02X%02X%02X",
                    b[3], b[2], b[1], b[0], b[5], b[4], b[7], b[6],
                    b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]);
        } catch (Exception e) {
            return "?";
        }
    }

    private static boolean isRegWrite(Instruction ins, String regName) {
        String rep = ins.toString();
        return rep.contains(regName) && (ins.getMnemonicString().equals("LEA")
                || ins.getMnemonicString().equals("MOV"));
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        String out = args.length > 0 ? args[0] : "/tmp/ghidra-xbl-thunks.tsv";

        Address dispatcher = toAddr(DISPATCHER);
        Function dispFn = getFunctionAt(dispatcher);
        if (dispFn == null) {
            println("NETHERITE: dispatcher function missing");
            return;
        }

        Listing listing = currentProgram.getListing();
        TreeSet<Address> sites = new TreeSet<>();
        ReferenceIterator it = currentProgram.getReferenceManager().getReferencesTo(dispatcher);
        while (it.hasNext()) {
            Reference r = it.next();
            if (r.getReferenceType().isCall()) {
                sites.add(r.getFromAddress());
            }
        }
        println("NETHERITE: " + sites.size() + " dispatcher call site(s)");

        PrintWriter pw = new PrintWriter(out);
        pw.println("thunk_func\tcall_site\tiid_addr\tiid_guid\tmethod_slot\tnote");

        for (Address site : sites) {
            Function fn = getFunctionContaining(site);
            if (fn == null) {
                pw.println("?\t" + site + "\t\t\t\tno function");
                continue;
            }
            // Scan the thunk body: capture address args (RCX/RDX/R8/R9) and the
            // first indirect call after the dispatcher call.
            Map<String, String> addrArgs = new LinkedHashMap<>();
            String slot = "";
            String note = "";
            boolean after = false;
            Instruction ins = listing.getInstructionAt(fn.getEntryPoint());
            int guard = 0;
            while (ins != null && guard++ < 4000) {
                String mn = ins.getMnemonicString();
                if (!after) {
                    for (String reg : new String[] { "RCX", "RDX", "R8", "R9" }) {
                        if (isRegWrite(ins, reg)) {
                            for (Object o : ins.getOpObjects(1)) {
                                if (o instanceof Scalar) {
                                    long v = ((Scalar) o).getUnsignedValue();
                                    if (v > 0x140000000L) {
                                        addrArgs.put(reg, Long.toHexString(v));
                                    }
                                }
                            }
                        }
                    }
                    if (ins.getAddress().equals(site)) {
                        after = true;
                    }
                } else {
                    if (mn.equals("CALL") && ins.getOpObjects(0).length > 0) {
                        StringBuilder sb = new StringBuilder();
                        boolean indirect = false;
                        for (Object o : ins.getOpObjects(0)) {
                            if (o instanceof ghidra.program.model.lang.Register) {
                                sb.append(((ghidra.program.model.lang.Register) o).getName());
                                indirect = true;
                            } else if (o instanceof Scalar) {
                                long v = ((Scalar) o).getSignedValue();
                                if (sb.length() > 0) {
                                    sb.append(v >= 0 ? "+" : "");
                                }
                                sb.append("0x").append(Long.toHexString(v));
                            }
                        }
                        if (indirect) {
                            slot = sb.toString();
                            break;
                        }
                        if (sb.toString().startsWith("0x")) {
                            note = "tailcall " + sb; // thunk forwards, no interface call
                            break;
                        }
                    }
                    if (mn.startsWith("RET")) {
                        note = "no indirect call";
                        break;
                    }
                }
                ins = ins.getNext();
                if (ins == null) {
                    break;
                }
            }

            String iidAddr = addrArgs.getOrDefault("RDX", addrArgs.getOrDefault("RCX", ""));
            String iidGuid = "";
            if (!iidAddr.isEmpty()) {
                try {
                    Address a = toAddr(Long.parseUnsignedLong(iidAddr, 16));
                    iidGuid = guid(a);
                    if (!(iidGuid.contains("-"))) {
                        iidGuid = "";
                    }
                } catch (Exception e) {
                    iidGuid = "";
                }
            }
            pw.println(fn.getName() + "\t" + site + "\t" + iidAddr + "\t" + iidGuid + "\t" + slot + "\t" + note);
        }
        pw.close();
        println("NETHERITE: wrote " + out);
    }
}
