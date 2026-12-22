#!/bin/sh
# The crate as a member of a larger workspace, which is how a product that keeps a copy
# of it beside its own crates has it: cargo loads the workspace, clippy, which is
# `cargo check` with its lints, accepts every target of every member, and rustdoc
# documents them. With other crates, every target is built too: two members that give
# a target one name write one file, which cargo warns of where it builds them.
#
#     ../oxirush-aper/protocols/tests/workspace_member.sh DIRECTORY [CRATE...]
#
# Run it from the directory of the crate, oxirush-ngap or oxirush-s1ap. DIRECTORY, which
# the script makes, becomes a workspace whose members are this crate and each other
# CRATE, the directory of one: they are links, and nothing is written into them. A
# member named oxirush-aper or oxirush-utils is the one of the others. Without one it
# comes from the directory that APER or UTILS names. The two are taken in place of those
# of crates.io and of those of Git, which this crate names while they are not released.
# The other protocol crate, which the tests take, is the member of that name. Without,
# each comes from the revision that the [patch.crates-io] of the manifest of this crate
# names, as in the repository, and a crate that the manifest does not patch from
# crates.io.
set -eu
directory=$1
shift
here=$(pwd)
[ -f "$here/build/revisions" ] || { echo "run it from the directory of a protocol crate" >&2; exit 2; }
mkdir "$directory"
members=
patches=
# The same crates in place of those that a manifest takes from Git.
of_git=
in_place() {
    patches="$patches
$1 = { path = \"$2\" }"
    of_git="$of_git
[patch.\"https://github.com/linouxis9/$1\"]
$1 = { path = \"$2\" }"
}
for crate in "$here" "$@"; do
    crate=$(cd "$crate" && pwd)
    name=$(sed -n 's/^name = "\(.*\)"$/\1/p' "$crate/Cargo.toml" | head -n 1)
    ln -s "$crate" "$directory/$name"
    members="$members\"$name\", "
    if [ "$name" = oxirush-aper ] || [ "$name" = oxirush-utils ]; then
        in_place "$name" "$name"
    fi
done
for crate in oxirush-aper oxirush-utils; do
    case "$crate" in
        oxirush-aper) directory_of=${APER:-} ;;
        *) directory_of=${UTILS:-} ;;
    esac
    if [ -n "$directory_of" ] && [ ! -e "$directory/$crate" ]; then
        in_place "$crate" "$(cd "$directory_of" && pwd)"
    fi
done
. "$(dirname "$0")/git_patches.sh"
while read -r crate url revision; do
    case "$crate" in
        oxirush-aper) directory_of=${APER:-} ;;
        oxirush-utils) directory_of=${UTILS:-} ;;
        *) directory_of= ;;
    esac
    if [ -n "$crate" ] && [ ! -e "$directory/$crate" ] && [ -z "$directory_of" ]; then
        patches="$patches
$crate = { git = \"$url\", rev = \"$revision\" }"
    fi
done <<PATCHES
$(git_patches "$here/Cargo.toml")
PATCHES
cat > "$directory/Cargo.toml" <<MANIFEST
[workspace]
resolver = "3"
members = [$members]

[patch.crates-io]$patches
$of_git
MANIFEST
cd "$directory"
cargo metadata --format-version 1 > /dev/null
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
if [ $# -gt 0 ]; then
    cargo build --workspace --all-targets 2> build.log || {
        cat build.log >&2
        exit 1
    }
    if grep -A 4 "output filename collision" build.log >&2; then
        exit 1
    fi
fi
