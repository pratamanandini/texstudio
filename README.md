<h1 align="center">Texstudio - LaTeX Editing and PDF Review for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat&labelColor=1f2328" alt="Version 2026.1"></p>

<p align="center"><i>Texstudio - LaTeX editor, PDF viewer, bibliography manager, syntax highlighting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Texstudio on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://pratamanandini.github.io/texstudio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Texstudio

Texstudio is a free, open-source LaTeX editor for Windows from the Texstudio project. It combines an editing window with syntax highlighting, an integrated PDF viewer, and bibliography and reference management, aimed at researchers and technical writers who compile documents locally with a TeX distribution.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 8 GB |
| GPU or network | No GPU required; network only for updates | Any DirectX 9 capable GPU |
| Storage | 200 MB for the editor | 4 GB or more for a full TeX distribution |
| Product-specific | A TeX distribution such as MiKTeX or TeX Live | MiKTeX with automatic package installation enabled |

## Recipes

### Recipe 1: Compile a document and open the PDF side by side

Build your first PDF and view output next to the source.

1. Open your `.tex` file with File, then Open.
2. Press F5, or click the green Build & View arrow on the toolbar.
3. Wait for the compiler log to finish in the lower message panel.
4. The internal PDF viewer opens in the right pane; drag the splitter to resize.

**Gotcha:** F5 runs the default compiler (usually PdfLaTeX); if your document needs XeLaTeX or LuaLaTeX, change it under Options, then Configure TeXstudio, then Build.

### Recipe 2: Jump from a source line to the matching PDF position

Navigate large documents by syncing editor and viewer.

1. Place the cursor on a line in the editor.
2. Right-click and choose Go to Source, or press Ctrl+Alt+Left click in the PDF for the reverse direction.
3. Confirm the viewer highlights the matching text block.
4. Use the same shortcut after every compile to keep both panes aligned.

**Gotcha:** Forward and inverse search need SyncTeX, which is on by default but must be enabled per compiler under Configure TeXstudio, then Build.

### Recipe 3: Insert a citation from a BibTeX file

Add references without typing keys from memory.

1. Add `\bibliography{refs}` and `\bibliographystyle{plain}` to your document.
2. Place the cursor where the citation belongs and press Ctrl+Shift+C, or use the BibTeX menu.
3. Pick your `.bib` file in the dialog and choose an entry from the list.
4. Insert the `\cite{key}` command and compile, then run BibTeX, then compile twice.

**Gotcha:** New bibliography entries only appear after the BibTeX pass plus two LaTeX passes; a single F5 run will show "?" markers.

### Recipe 4: Complete a command with the autocompleter

Speed up typing with inline command suggestions.

1. Start typing a backslash command, for example `\begin{`.
2. Watch the completion popup list environments and commands.
3. Press Enter or Tab to accept the highlighted suggestion.
4. For arguments, press Ctrl+Space to reopen the list if it closed.

**Gotcha:** The completer only knows commands from packages listed in your preamble, so add `\usepackage{...}` before expecting package-specific suggestions.

### Recipe 5: Compile with XeLaTeX for Unicode and system fonts

Switch the build tool when the default engine rejects your characters.
​
1. Open Options, then Configure TeXstudio, then Build.
2. Set the Default Compiler to XeLaTeX.
3. Add `\usepackage{fontspec}` and select fonts with `\setmainfont{...}` in the preamble.
4. Press F5 to build and confirm Unicode text renders in the PDF.

**Gotcha:** The Build settings apply per document if you save a `.txsprofile`; a global change can silently break other projects that rely on PdfLaTeX.

### Recipe 6: Fix a broken line with the log and error navigation

Diagnose a compile failure from the message panel.

1. Compile and watch the Messages panel at the bottom for red error lines.
2. Click an error entry to jump the cursor to the offending source line.
3. Read the reported line number and package name in the log pane.
4. Correct the command, then rebuild with F5.

**Gotcha:** Line numbers in the log can drift by one from the editor after a failed partial compile, so trust the message text over the number.

## FAQ

### How do I change the default compiler in Texstudio?

Open Options, then Configure TeXstudio, then Build, and set Default Compiler to PdfLaTeX, XeLaTeX, LuaLaTeX, or another engine. Changes apply to new builds immediately, and per-document overrides live in the same dialog under the current file.

### Why does the internal PDF viewer show an outdated document?

The viewer refreshes after a successful build. If the PDF looks stale, check the Messages panel for a failed compile, confirm the output path in Configure TeXstudio, then Build, and rebuild with F5.

### Can Texstudio manage `.bib` files and citation keys?
​
Yes. Add your bibliography file in the document, then use the BibTeX menu or Ctrl+Shift+C to browse entries and insert `\cite` commands. The completer also lists citation keys once the `.bib` file is registered.

### How do I enable forward and inverse search between source and PDF?

Enable SyncTeX in Configure TeXstudio under Build, compile once with the option active, then use Ctrl+Alt+Left click in the PDF or Go to Source in the editor to jump between matching positions.

## Notes

Texstudio is developed by the Texstudio project and distributed under the GPL. Windows, MiKTeX, TeX Live, and BibTeX are the property of their respective owners. Feature names and dialog labels follow the current release and may differ slightly between versions.

<!-- m:97ff5ac300 -->

