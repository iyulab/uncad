#!/bin/bash
# Refreshes crates/libredwg-sys/vendor/libredwg/ from the lib/libredwg git
# submodule, after `git submodule update --remote` (or any other submodule
# pointer move).
#
# Why this exists: crates.io only packages files inside a crate's own
# directory, and a downstream consumer building from crates.io has no
# lib/libredwg submodule (no .git checkout) to fall back to. So build.rs
# compiles from this vendored copy, not the submodule directly -- see
# docs/ARCHITECTURE.md's "Build" section.
#
# This script re-derives the exact file set by tracing the real #include
# graph from the .c files build.rs compiles (LIBREDWG_SOURCES in build.rs),
# rather than copying all of lib/libredwg/src (which also has the three
# JSON/GeoJSON .c files this crate deliberately never builds -- see
# EXCLUDED_JSON_SOURCES in build.rs -- plus test/example content). If
# upstream adds a new #include this list doesn't yet know about, the next
# `cargo build` fails loudly with a file-not-found from the C compiler --
# add the missing file's search dir below and re-run. build.rs registers
# the whole vendor/libredwg directory with cargo:rerun-if-changed, so that
# next build really does recompile from the refreshed copy (no `cargo
# clean` needed).
#
# The vendored copy carries local patches (each marked "uncad local patch";
# docs/CAVEATS.md, "Local patches to the vendored LibreDWG"), kept as files in
# crates/libredwg-sys/patches/. This script deletes and recopies the whole
# directory and then re-applies them (scripts/libredwg-patches.sh apply); a
# patch that no longer applies to the new upstream stops the script. build.rs
# also counts the markers per file and fails the build until they are back.
#
# Files are copied from the submodule's object store (git show HEAD:<path>),
# not its working tree, so the copy is upstream's bytes whatever line-ending
# conversion that checkout uses.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SUBMODULE_SRC="$REPO_ROOT/lib/libredwg/src"
SUBMODULE_INCLUDE="$REPO_ROOT/lib/libredwg/include"
SUBMODULE_PROGRAMS="$REPO_ROOT/lib/libredwg/programs"
VENDOR_DIR="$REPO_ROOT/crates/libredwg-sys/vendor/libredwg"

if [ ! -d "$SUBMODULE_SRC" ]; then
    echo "error: $SUBMODULE_SRC not found -- run 'git submodule update --init' first" >&2
    exit 1
fi

# Same 30 .c files as LIBREDWG_SOURCES in crates/libredwg-sys/build.rs.
COMPILED_SOURCES=(
    acds.c bits.c classes.c codepages.c common.c decode.c decode2.c
    decode_r11.c decode_r2007.c downconvert.c dwg.c dwg_api.c dxfclasses.c
    dynapi.c encode.c encode2.c encode_acds.c encode_r2007.c free.c geom.c
    hash.c in_dxf.c logging.c mman.c objects.c out_dxf.c out_dxfb.c plugin.c
    print.c reedsolomon.c
)

SEARCHDIRS=("$SUBMODULE_SRC" "$SUBMODULE_INCLUDE" "$SUBMODULE_SRC/codepages" "$SUBMODULE_PROGRAMS")

declare -A VISITED
QUEUE=()

resolve() {
    local inc="$1"
    for d in "${SEARCHDIRS[@]}"; do
        if [ -f "$d/$inc" ]; then
            echo "$d/$inc"
            return 0
        fi
    done
    return 1
}

for s in "${COMPILED_SOURCES[@]}"; do
    QUEUE+=("$SUBMODULE_SRC/$s")
done

while [ ${#QUEUE[@]} -gt 0 ]; do
    cur="${QUEUE[0]}"
    QUEUE=("${QUEUE[@]:1}")
    [ -n "${VISITED[$cur]:-}" ] && continue
    if [ ! -f "$cur" ]; then
        echo "warning: $cur referenced but missing" >&2
        continue
    fi
    VISITED[$cur]=1
    incs=$(grep -oE '#[[:space:]]*include[[:space:]]*"[^"]+"' "$cur" | sed -E 's/#[[:space:]]*include[[:space:]]*"([^"]+)"/\1/' || true)
    while IFS= read -r inc; do
        [ -z "$inc" ] && continue
        resolved=$(resolve "$inc" || true)
        if [ -z "$resolved" ]; then
            # e.g. signature.spec: only reachable from `#if 0` dead code in
            # decode.c/decode_r2007.c/encode.c and doesn't exist upstream at
            # all -- expected to be unresolved, not a bug in this script.
            continue
        fi
        [ -z "${VISITED[$resolved]:-}" ] && QUEUE+=("$resolved")
    done <<< "$incs"
done

rm -rf "$VENDOR_DIR"
mkdir -p "$VENDOR_DIR"
for f in "${!VISITED[@]}"; do
    # Normalized: an include can reach a file through `..`
    # (src/../programs/my_stat.h), which a filesystem resolves and a git
    # path does not.
    rel="$(realpath -m --relative-to="$REPO_ROOT/lib/libredwg" "$f")"
    dest="$VENDOR_DIR/$rel"
    mkdir -p "$(dirname "$dest")"
    git -C "$REPO_ROOT/lib/libredwg" show "HEAD:$rel" >"$dest"
done
git -C "$REPO_ROOT/lib/libredwg" show "HEAD:COPYING" >"$VENDOR_DIR/COPYING"

# Record which upstream commit this copy is, so a reader (and a check
# that the submodule and the copy have not drifted apart) can tell.
{
    echo "# The upstream LibreDWG commit this vendored copy was taken from: the"
    echo "# lib/libredwg submodule's commit at the last scripts/sync-libredwg-vendor.sh"
    echo "# run. The files that differ from it carry an \"uncad local patch\" comment"
    echo "# (docs/CAVEATS.md, \"Local patches to the vendored LibreDWG\")."
    echo "commit $(git -C "$REPO_ROOT/lib/libredwg" rev-parse HEAD)"
    echo "date $(git -C "$REPO_ROOT/lib/libredwg" log -1 --format=%cI HEAD)"
} > "$VENDOR_DIR/../UPSTREAM"

echo "Synced ${#VISITED[@]} files into $VENDOR_DIR"
"$REPO_ROOT/scripts/libredwg-patches.sh" apply
echo "Next: cargo build -p libredwg-sys, and if LIBREDWG_SOURCES in build.rs needs updating, update it now."
