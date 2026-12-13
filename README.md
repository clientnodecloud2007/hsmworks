<h1 align="center">Hsmworks - CNC Toolpath CAM Add-in on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Hsmworks - CAM software, CNC toolpaths, SolidWorks add-in, machining strategies</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hsmworks on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install in One Click</h2>

<p align="center">
  <a href="https://clientnodecloud2007.github.io/hsmworks/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Hsmworks

Hsmworks is computer-aided manufacturing software from Autodesk that runs as an add-in inside SolidWorks on Windows. It generates toolpaths and machining strategies for CNC mills directly from SolidWorks part and assembly models.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | Six-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 4.0 capable, 2 GB VRAM | Certified workstation card, 4 GB VRAM |
| Storage | 10 GB free | SSD with 20 GB free |
| SolidWorks | 2021 or newer, same bitness | Current release matching Hsmworks version |

## Recipes

### Recipe 1: Set up a new milling job

Attach a machining setup to an existing SolidWorks part so toolpaths have stock and a work coordinate system.

1. Open the part in SolidWorks, then click the Hsmworks tab on the CommandManager.
2. Click New Job, choose Milling, and pick the machine from the Setup dialog.
3. Select the model faces and set the Stock tab, either automatic or a defined block.
4. Define the WCS origin on a corner or center of the stock, then click OK.

**Gotcha:** If the SolidWorks part was edited after the job was created, right-click the Setup and choose Refresh to rebuild stock.
​
### Recipe 2: Generate a 2D contour toolpath

Cut a profile around a selected chain of edges with a chosen end mill.
​
1. In the browser, right-click the Setup and choose New Operation, then 2D Contour.
2. Select the contour edges or a sketch chain and confirm the cut direction arrows.
3. On the Tool tab, select an end mill from the library or create one with diameter and flute length.
4. Set the Passes tab for multiple depths, then click Generate Toolpath.

**Gotcha:** Open chains cause the toolpath to fail silently, so close the loop or enable the open contour option.

### Recipe 3: Simulate a toolpath before posting

Check for gouges, collisions, and rapid moves against stock and fixtures.

1. Select the operation or the whole Setup in the browser.
2. Click Simulate on the Hsmworks toolbar to launch the simulation window.
3. Turn on Stock and Fixture visibility, then press Play and watch for red collision flags.
4. Use the Step button to inspect suspect moves, then close and edit the operation.

**Gotcha:** Simulation only checks what you have modeled, so add vise and clamp solids to the Setup before trusting the result.
​
### Recipe 4: Post-process to a machine control file

Produce G-code that matches a specific CNC controller.

1. Right-click the Setup in the browser and choose Post Process.
2. In the Post Process dialog, select the machine configuration and the post processor for your control.
3. Set the output folder and file name, and choose whether to open the file after posting.
4. Click Post to write the NC file.

**Gotcha:** Wrong post selections produce toolpath code the controller cannot read, so verify the post name against your control before running the file.

### Recipe 5: Create and reuse a tool library entry

Save a cutter with speeds and feeds so every job uses consistent parameters.

1. Open the Tool Library from the Hsmworks toolbar or the operation's Tool tab.
2. Click New Tool, choose the tool type, and enter diameter, flute count, and material.
3. Fill the Cutting Data tab with spindle speed, feed rate, and coolant, then click Save.
4. In future operations, open the library and select this tool from the list.

**Gotcha:** Library changes apply only to tools that are re-selected, so update the operation tool after editing an existing entry.

### Recipe 6: Export a setup sheet for the shop floor

Give the operator a printable document with tools, offsets, and operations.

1. Right-click the Setup in the browser and choose Setup Sheet.
2. Pick the HTML or Excel template in the Setup Sheet dialog.
3. Choose the output path and which operations and tool data to include.
4. Click OK to generate the file, then open and print it.

**Gotcha:** Custom templates must be placed in the Hsmworks templates folder, or the dialog will not list them.

## FAQ

### How do I switch the post processor for one setup without changing the default?

Open the Post Process dialog for that Setup and pick a different post from the list. The selection is saved with the setup, not the application, so other jobs keep their own posts.

### Can I machine a model that lives in a SolidWorks assembly?

Yes. Create the job against the assembly or the individual part component, and define fixtures and clamps as additional solids in the same document so simulation sees them.

### Why does a toolpath regenerate with cut depths different from what I entered?

Stock definition changed after the operation was created. Refresh the Setup so stock reflects the current model, then regenerate the operation to apply the new depths.

### Where does Hsmworks store my custom tools and templates?

Tool libraries, post processors, and setup sheet templates live in folders configured under the Hsmworks preferences. Back up those folders to keep customizations across upgrades.

## Notes

Hsmworks is a product of Autodesk. SolidWorks is a trademark of Dassault Systemes. This page describes typical usage of the Windows add-in and is not affiliated with or endorsed by either company.

<!-- m:b82984a387 -->

