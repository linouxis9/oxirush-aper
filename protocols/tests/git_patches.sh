# The crates that the [patch.crates-io] of the manifest of a protocol crate takes from a
# revision of their repository, which crates.io does not have while it is not a release:
# oxirush-aper, oxirush-utils, and the other protocol crate, oxirush-ngap or oxirush-s1ap,
# which the tests take. package.sh and workspace_member.sh take them from here, so that
# the package alone and a larger workspace build the crate and its tests with the
# revisions that the repository builds them with.
#
#     . "$(dirname "$0")/git_patches.sh"
#     git_patches Cargo.toml    # prints NAME URL REVISION, a line for each
git_patches() {
    awk '
        /^\[/ { patches = ($0 == "[patch.crates-io]"); next }
        patches && /^oxirush-[a-z0-9]+ = \{ git = "[^"]+", rev = "[0-9a-f]+" \}$/ {
            split($0, field, "\"")
            print $1, field[2], field[4]
        }
    ' "$1"
}
