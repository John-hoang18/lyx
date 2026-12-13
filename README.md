<h1 align="center">Lyx - Markdown Note-Taking App on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a65c2?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Lyx - markdown notes, quick search, notebook organization, daily writing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Lyx on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Download and Install</h2>
​
<p align="center">
  <a href="https://john-hoang18.github.io/lyx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Lyx

Lyx is a lightweight note-taking application for Windows built by an independent team. It combines markdown writing with fast search across notebooks, aimed at daily notes and research work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 |
| CPU | Dual-core 1.5 GHz | Quad-core 2.0 GHz or faster |
| RAM | 2 GB | 8 GB |
| Network | Not required for local notes | Connection for optional cloud sync |
| Storage | 200 MB free space | 1 GB free space for large notebooks |
| Notebook size | Up to 500 notes per notebook | Split larger collections across notebooks |

## Recipes

### Recipe 1: Create a notebook and your first markdown note

Set up a fresh notebook and write a note in markdown.

1. Open Lyx and click **File > New Notebook**.
2. Name the notebook and choose a folder on disk.
3. Click **New Note** in the notebook toolbar.
4. Type a title and write markdown in the editor pane.
5. Press **Ctrl+S** to save; the note appears in the sidebar list.

**Gotcha:** Notebook names cannot be renamed after creation without closing and recreating the notebook.

### Recipe 2: Search across all notebooks for a phrase

Find a specific phrase in every notebook you have open.

1. Press **Ctrl+Shift+F** to open global search.
2. Type the phrase or keyword.
3. Toggle **All notebooks** in the search scope dropdown.
4. Click a result to jump to that note with the match highlighted.

**Gotcha:** Search does not index unsaved edits, so save with Ctrl+S before searching.

### Recipe 3: Import an existing markdown file into a notebook

Bring a `.md` file from disk into Lyx without retyping it.

1. Select the target notebook in the sidebar.
2. Choose **File > Import > Markdown File**.
3. Pick the `.md` file in the file dialog.
4. Confirm the title and click **Import**.

**Gotcha:** Files with YAML front matter keep it as plain text; Lyx does not parse front matter fields.

### Recipe 4: Export a note to HTML or PDF

Produce a shareable copy of a single note.

1. Open the note you want to export.
2. Click **File > Export**.
3. Choose **HTML** or **PDF** from the format list.
4. Select the destination folder and click **Save**.

**Gotcha:** PDF export uses the system print pipeline, so installed printers affect page layout.

### Recipe 5: Link notes together with wiki-style references

Connect related notes so you can jump between them.

1. Type `[[` in the editor to open the note link picker.
2. Start typing the target note title and select it from the list.
3. Press **Enter** to insert the link.
4. Click the rendered link in preview mode to test navigation.

**Gotcha:** Renaming a linked note breaks the link unless you update the reference manually.

### Recipe 6: Back up all notebooks to a single archive

Keep a portable copy of every notebook before a major change.

1. Go to **Tools > Backup Notebooks**.
2. Choose a destination folder outside your notebook directory.
3. Select which notebooks to include.
4. Click **Create Backup** and confirm the archive is written.

**Gotcha:** The backup is a zip of raw files; attachments stored outside the notebook folder are not included.

## FAQ

### Can I keep notebooks in a Dropbox or OneDrive folder?
Yes. Point a notebook at a synced folder and Lyx writes plain files there. Avoid editing the same notebook on two machines at once, since sync conflicts can duplicate notes.

### Does Lyx support attachments and images?
Images inserted with markdown syntax render in preview if they sit inside the notebook folder. Other file types are stored as plain links and open in their default Windows app.

### How do I move a notebook to another drive?
Close the notebook in Lyx, move its folder with File Explorer, then reopen it with **File > Open Notebook** and point at the new path.

### Can I change the editor font and theme?
Open **Settings > Appearance** to pick a font, size, and light or dark theme. Editor settings apply per user, not per notebook.

## Notes

Lyx is a product of its independent development team. Windows is a trademark of Microsoft Corporation. Markdown is an open format with no single owner. Refer to the official Lyx release notes for version-specific behavior.

<!-- m:22526f7ed5 -->

