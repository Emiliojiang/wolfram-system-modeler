<h1 align="center">Wolfram System Modeler - Multi-Domain Modeling and Simulation on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Wolfram System Modeler - Modelica modeling, FMI co-simulation, control systems, simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Wolfram System Modeler on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://emiliojiang.github.io/wolfram-system-modeler/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Wolfram System Modeler

Wolfram System Modeler is a drag-and-drop modeling and simulation environment from Wolfram Research for building multi-domain models in the Modelica language. It ships as a Windows desktop application with a component library, simulation kernel, and FMI export for co-simulation with other tools.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 3.3 capable | Dedicated GPU with OpenGL 4.x |
| Storage | 10 GB free disk space | 20 GB SSD space |
| Modelica | System Modeler 13 or later | Latest release with MSL bundled |

## Recipes

### Recipe 1: Build a first model from the component library

Drag parts onto the canvas and wire them into a runnable model.

1. Open File > New > Model and name it in the Class Browser dialog.
2. Expand the Libraries palette and drag a `Resistor` and `VoltageSource` from Modelica.Electrical.Analog.
3. Draw connectors between the component pins and click Build Model to validate.
4. Open Simulation Center, set Stop Time, and click Simulate.

**Gotcha:** An unconnected pin fails the build; the Messages pane names the offending connector.

### Recipe 2: Simulate a model and inspect plotted results

Run the model and confirm output variables behave as expected.
​
1. In Simulation Center, set Stop Time and Solver (for example DASSL).
2. Click Simulate and wait for the progress bar to finish.
3. In the Variables tree, tick the signals you want to plot.
4. Use the plot toolbar to zoom and read a cursor value at a time point.

**Gotcha:** Variables not marked as outputs or not present in the result file will not appear in the plot list.

### Recipe 3: Switch to a stiff solver for a failing simulation
​
Fix a simulation that stalls or returns solver errors.

1. Open Simulation Center and select the simulation settings.
2. Change the solver from explicit to a stiff option such as DASSL or Radau.
3. Lower the tolerance or adjust the step size, then re-run.
4. Review the Messages pane for the new solver diagnostics.

**Gotcha:** Stiff solvers add overhead on non-stiff models; only switch when the default solver reports instability.

### Recipe 4: Export a model as an FMI co-simulation unit

Package the model for use in another simulation tool.

1. Select the model in the Class Browser and open File > Export > FMU.
2. Choose FMI version (2.0 or 3.0) and Co-Simulation mode in the dialog.
3. Pick an output folder and confirm the `.fmu` archive is written.
4. Import the `.fmu` into your target tool and verify its inputs and outputs map correctly.

**Gotcha:** FMI export supports a subset of Modelica; unsupported constructs and external functions can fail silently at build time.

### Recipe 5: Add a custom component with the model editor

Create a reusable block instead of copying a subsystem around.

1. Open File > New > Model and enter a class name in the Class Browser.
2. Add the component diagram and declare connectors in the text view.
3. Save the class so it appears in your package tree.
4. Drag the new class from the package onto another model's canvas and wire it up.
​
**Gotcha:** Connector types and causality must match at every pin, or the build reports a type mismatch.

### Recipe 6: Compare two parameter sets side by side
​
Evaluate how a parameter change affects the response.

1. Duplicate the model class and change the parameter values in the second copy.
2. Simulate both models and keep both result sets open.
3. In the plot view, overlay the two result files.
4. Use the cursor and legend to read the difference at the quantity of interest.

**Gotcha:** Overlaid result files must share variable names, otherwise the plotting view cannot match signals.

## FAQ

### Can I run Modelica models from Wolfram Language?

Yes. System Modeler exposes a link so Wolfram Language can load, simulate, and plot models, and scripted simulation runs use the same kernel as the desktop interface.

### Which FMI versions does the FMU export support?

Export offers FMI 2.0 and FMI 3.0 in Co-Simulation mode. Model Exchange export is not offered from the desktop export dialog.

### Does System Modeler ship with the Modelica Standard Library?

Yes, the bundled Modelica Standard Library is installed with the product. You can also load additional Modelica libraries from the Libraries palette.

### Can I open models created in other Modelica tools?

Yes, provided the model and its dependencies use compatible Modelica syntax and the required libraries are installed locally. Otherwise the build reports missing classes.

## Notes

Wolfram System Modeler and Wolfram Research are trademarks of Wolfram Research, Inc. Modelica is a trademark of the Modelica Association. Windows is a trademark of Microsoft Corporation. Feature availability and dialog names can differ between releases.

<!-- m:b2e2b9bcdf -->
