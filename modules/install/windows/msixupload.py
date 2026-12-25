"""Kitokey-<version>-x64.msixupload, what Partner Center takes (D262): the package as msix.py made it and, beside it,
.appxsym, a zip of the programs' .pdb, from which the Store gives a crash its names (Microsoft, *Packaging an MSIX*).

Usage: msixupload.py <the .msix> <the version's symbols, as scripts/symbols.py keeps them> <out>
"""
import io
import os
import sys
import zipfile

package, symbols, out = sys.argv[1:4]
name = os.path.basename(package).removesuffix(".msix")
held = io.BytesIO()
with zipfile.ZipFile(symbols) as kept, zipfile.ZipFile(held, "w", zipfile.ZIP_DEFLATED) as symbols_only:
    for entry in kept.namelist():
        if entry.endswith(".pdb"):
            symbols_only.writestr(entry, kept.read(entry))
path = os.path.join(out, f"{name}.msixupload")
with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as upload:
    upload.write(package, os.path.basename(package))
    upload.writestr(f"{name}.appxsym", held.getvalue())
print(path)
