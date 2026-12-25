# Cheno-Writer (Rust + Tauri)

A lightweight, paginated desktop word processor built with **Tauri v2** (a small Rust shell around a web-based editor). It opens and saves `.docx`, `.odt` and `.txt` files. Current version: **2.1.0**.

## Project Structure
- `src-tauri/` — Rust shell, Tauri v2 configuration and bundler settings (`.deb` and AppImage targets)
- `ui/` — the editor itself: `index.html` (all the editor logic and styling), `jszip.min.js` (reads and writes the `.docx`/`.odt` zip containers) and `fonts/` (the bundled fonts)
- `.github/workflows/build-deb.yml` — GitHub Actions build that produces the Linux `.deb` installer for Intel/AMD (amd64)
- `.github/workflows/build-deb-arm.yml` — GitHub Actions build that produces the Linux `.deb` installer for ARM (arm64)
- `.github/workflows/build-windows.yml` — GitHub Actions build that produces a Windows installer (`.exe`, NSIS)

Both workflows run on pushes to `main`/`master`, on pull requests and on manual dispatch. On a `v*` tag they also attach the installer to the GitHub Release.

## Download and Install
Get the latest installer from the **Releases** page of this repository. There is nothing to build and nothing else to install.

**Windows 10 or 11 (64-bit):** download the `.exe` installer and run it.

**Debian 12 or newer (and Ubuntu 22.04 or newer):** download the `.deb` that matches your computer and install it:
- `Cheno-Writer_2.2.0_amd64.deb` for ordinary Intel/AMD computers
- `Cheno-Writer_2.2.0_arm64.deb` for ARM computers such as a Raspberry Pi running a 64-bit OS

```bash
sudo apt install ./Cheno-Writer_2.2.0_amd64.deb
```
(Use the `arm64` file name on ARM.) Cheno-Writer then appears in your applications menu.

### Using Cheno-Writer to open your documents
The installers register Cheno-Writer for `.docx`, `.odt` and `.txt` files, so it appears in your system's **Open with** list for those files. Double-clicking a document, or choosing **Open with → Cheno-Writer**, starts Cheno-Writer with that file already open, and Ctrl+S then saves back to it. If Cheno-Writer is already running, the file opens in a new Cheno-Writer window.

Windows and Linux don't let an app make itself the default, so choose it once yourself:
- **Windows:** right-click a document, choose **Open with → Choose another app**, pick **Cheno-Writer**, tick **Always use this app** and click OK. Do this once for each file type you want (`.docx`, `.odt`, `.txt`).
- **Linux:** right-click a document, choose **Properties → Open With**, pick **Cheno-Writer** and click **Set as default** (the wording depends on your file manager).

After installing a newer version over an old one, the system may remember the earlier choice; if so, pick Cheno-Writer again.

## Using Cheno-Writer

**The window.** A toolbar across the top holds Open, Save, Save As, the document name, page size, font, font size, the Bold / Italic / Underline buttons, the text colour button and the four alignment buttons. A status bar at the bottom shows the current page, the page count and the word count (plus messages such as "Opened …" or "Saved …").

**Pages.** The document is shown as real paper sheets, laid out live as you type. Choose **A4** (default), **A3** or **A5** from the page-size menu. Margins are 0.5 inch on every side. If the window is narrower than the page, the sheets scale down to fit.

**Opening files.** Click **Open…** (Ctrl+O), pick a `.docx`, `.odt` or `.txt` file in the file chooser and it opens. You can also open a document straight from your file manager (see above). Text, bold, italic, underline, text colour, font, font size and paragraph alignment are read from `.docx` and `.odt` files. Fonts the app doesn't have are mapped to the closest bundled one (see Fonts). Other content such as images, tables and headers is not loaded. If you have unsaved changes you are asked to confirm before another file replaces them.

**Saving files.** **Save** (Ctrl+S) writes your changes straight back to the file you opened, in the same format, with no questions asked. If the document hasn't been saved yet, Save opens the **Save As** chooser, where you pick the folder, the name and the type: Word document (`.docx`), OpenDocument text (`.odt`) or Plain text (`.txt`). **Save As…** (Ctrl+Shift+S) always lets you choose a new place or name. If you change the **Name** box on an opened file and press Save, the chooser opens in the same folder with the new name filled in, so you never overwrite another file by accident. `.txt` keeps the text only, with no formatting, and the status bar tells you when a save drops formatting. The window title shows `*` while there are unsaved changes, and closing with unsaved changes asks first.

**Editing.** Typing, Enter, Backspace/Delete (including by word and by line), arrow-key movement across page boundaries, selection, cut, copy, paste and IME/composed input all work. Pasting from outside the app brings in plain text. Copying and pasting inside Cheno-Writer keeps the formatting. Dragging and dropping text is disabled.

**Undo/redo:** Ctrl+Z, and Ctrl+Y or Ctrl+Shift+Z (up to 200 steps; quick typing is grouped into one step).

| Shortcut | Action |
|---|---|
| Ctrl+O | Open |
| Ctrl+S | Save (overwrites the open file) |
| Ctrl+Shift+S | Save As |
| Ctrl+L / Ctrl+E / Ctrl+R / Ctrl+J | Align left / centre / right / justify |
| Ctrl+B / Ctrl+I / Ctrl+U | Bold / italic / underline |
| Ctrl+Z | Undo |
| Ctrl+Y or Ctrl+Shift+Z | Redo |

(On macOS, Cmd works in place of Ctrl.)

## Formatting
Bold, italic and underline are available from the toolbar and the keyboard.
- With nothing selected, a button only changes the text you type **from that point on**; text you already typed keeps its formatting. Turn a style on, type, then turn another on (or off) and carry on.
- With text selected, the button toggles that style on the selection only. If every character in the selection already has the style it is removed, otherwise it is added to all of them.
- Moving the caret picks up the formatting of the character before it, and the toolbar buttons show what is active.
- The **font** menu works the same way: with nothing selected it sets the font for text you type from now on (earlier text keeps its font); with text selected it changes just that text. The menu shows the font at the caret, and is blank if the selection mixes fonts.
- The **size** menu (in points: 6 to 72) works the same way. The default is 10.5pt. Each line is as tall as the biggest character on it, so a line of small text stays tight and a line with one large word grows to fit it. Sizes from opened files that aren't in the menu (for example 9.5pt) are added to it.
- The **text colour** button (a letter **A** with a coloured bar under it) opens a palette of 16 colours, an **Automatic** option (the default black) and two ways to choose any other colour: the **Custom** colour picker, or typing a hex code such as `#1E90FF` and pressing **Set**. It works like the font and size menus: with nothing selected it sets the colour for text you type from now on, so you can type in blue, switch to yellow and the blue text stays blue; with text selected it recolours just that text. The bar under the **A** shows the colour at the caret, or a rainbow if the selection mixes colours.
- **Alignment** (left, centre, right, justified) belongs to a whole paragraph, so the four alignment buttons (or Ctrl+L, Ctrl+E, Ctrl+R, Ctrl+J) change the paragraph the caret is in, or every paragraph the selection touches. A new paragraph made with Enter starts with the alignment of the one before it, and the button for the current paragraph is shown pressed. Everything stays left aligned until you change it.
- Formatting is stored per character, so changing a style, font, size or colour never alters text typed earlier.
- Line spacing is fixed at 1.35 times the font size, with no space between paragraphs. Every Enter starts a new paragraph.

## Fonts
Cheno-Writer ships with its own fonts, so the font menu is the same on every computer and does not depend on what is installed. Nothing needs to be installed and no restart is needed.

| Menu name | Notes |
|---|---|
| Liberation Serif | Default; metric-compatible with Times New Roman |
| Liberation Sans | Metric-compatible with Arial |
| Liberation Mono | Metric-compatible with Courier New |
| Liberation Sans Narrow | Metric-compatible with Arial Narrow |
| OpenDyslexic | Designed to be easier to read for people with dyslexia |

Regular, bold, italic and bold italic are bundled for the Liberation fonts. For OpenDyslexic the editor loads the regular face only, so bold and italic on it are synthesised by the browser engine. Licences are in `ui/fonts/LICENSES.txt`.

When you open a file that uses another font, Cheno-Writer picks the nearest one: names containing *dyslexic*, *narrow*/*condensed*, *mono*/*courier*/*consolas*/*menlo*/*monaco*/*code* or *sans*/*arial*/*helvetica*/*calibri*/*verdana*/*tahoma*/*segoe*/*roboto*/*lato*/*inter* map to the matching bundled font, and everything else becomes Liberation Serif.

## Compatibility with Word and LibreOffice
Exported files describe the same layout the editor shows: the same page size, 0.5 inch margins, line spacing, paragraph alignment, font, size, text colour, bold, italic, underline and kerning, so text wraps the same way in Word or LibreOffice Writer as it does on screen. A page break can still land one line apart, because Word and Writer space the top of a paragraph slightly differently. Files written in Word with other fonts will look different in Cheno-Writer, since those fonts are replaced by the bundled ones, and if you save such a file again the font names in it change to the bundled ones. Text colours set directly on the text in Word or LibreOffice come through with the exact shade; colours that come from a named style or a theme are not read.

Not supported: images, tables, lists, headings and styles, highlight and background colours, headers/footers, page numbers, find and replace, spell-checking, and printing.
