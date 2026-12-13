#!/bin/sh
# The package that crates.io would hold of a protocol crate, alone: cargo makes it, and
# its tests are built and run from it, outside the repository, with every feature and
# with none. The package has what `include` of the manifest lists, so a test that needs
# a file or a dependency which the package does not have fails here.
#
#     ../oxirush-aper/protocols/tests/package.sh DIRECTORY
#
# Run it from the directory of the crate, oxirush-ngap or oxirush-s1ap.
# DIRECTORY, which the script makes, has the package as cargo writes it, unpacked, and
# what cargo builds of it. The files of the package are those of the working directory,
# committed or not. oxirush-aper and oxirush-utils come from the directories that APER
# and UTILS name. Without, each comes from the revision that the [patch.crates-io] of the
# manifest names, as the other protocol crate, which the tests take, does, as in the
# repository: cargo leaves the patches out of the package. A crate that the manifest does
# not patch comes from crates.io.
set -eu
directory=$1
here=$(pwd)
[ -f "$here/build/revisions" ] || { echo "run it from the directory of a protocol crate" >&2; exit 2; }
mkdir "$directory"
directory=$(cd "$directory" && pwd)
# The options of cargo that say where a crate is, when a directory is given for it.
set --
for crate in oxirush-aper oxirush-utils; do
    case "$crate" in
        oxirush-aper) directory_of=${APER:-} ;;
        *) directory_of=${UTILS:-} ;;
    esac
    if [ -n "$directory_of" ]; then
        set -- "$@" --config "patch.crates-io.$crate.path=\"$(cd "$directory_of" && pwd)\""
    fi
done
. "$(dirname "$0")/git_patches.sh"
while read -r crate url revision; do
    case "$crate" in
        oxirush-aper) directory_of=${APER:-} ;;
        oxirush-utils) directory_of=${UTILS:-} ;;
        *) directory_of= ;;
    esac
    if [ -n "$crate" ] && [ -z "$directory_of" ]; then
        set -- "$@" --config "patch.crates-io.$crate.git=\"$url\"" \
            --config "patch.crates-io.$crate.rev=\"$revision\""
    fi
done <<PATCHES
$(git_patches "$here/Cargo.toml")
PATCHES
cd "$here"
cargo package "$@" --no-verify --allow-dirty --target-dir "$directory/target"
package=$(ls "$directory/target/package/"*.crate)
tar -xzf "$package" -C "$directory"
cd "$directory/$(basename "$package" .crate)"
echo "$(basename "$package"): $(wc -c < "$package") octets, $(find . -type f | wc -l) files"
export CARGO_TARGET_DIR="$directory/target"
cargo test "$@" --all-features
cargo test "$@"
