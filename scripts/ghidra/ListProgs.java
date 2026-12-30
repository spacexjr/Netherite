import ghidra.app.script.GhidraScript;
import ghidra.framework.model.*;
import ghidra.program.model.listing.*;
public class ListProgs extends GhidraScript {
  public void run() throws Exception {
    Project p = state.getProject();
    ProjectData pd = p.getProjectData();
    DomainFolder root = pd.getRootFolder();
    for (DomainFile f : root.getFiles()) println("FILE: " + f.getName() + " " + f.getContentType());
    println("DONE");
  }
}
