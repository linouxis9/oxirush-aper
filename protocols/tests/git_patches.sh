# The crates that the manifest of a protocol crate takes from a revision of their
# repository, which crates.io does not have while it is not a release: oxirush-aper and
# oxirush-utils in [dependencies], and in [patch.crates-io] the other protocol crate,
# oxirush-ngap or oxirush-s1ap, which the tests take. package.sh and workspace_member.sh
# take them from here, so that the package alone and a larger workspace build the crate
# and its tests with the revisions that the repository builds them with.
#
#     . "$(dirname "$0")/git_patches.sh"
#     git_patches Cargo.toml    # prints NAME URL REVISION, a line for each
git_patches() {
    awk '
        /^\[/ { read = ($0 == "[dependencies]" || $0 == "[patch.crates-io]"); next }
        read && !named[$1] && match($0, /git = "[^"]+", rev = "[0-9a-f]+"/) {
            split(substr($0, RSTART), field, "\"")
            print $1, field[2], field[4]
            named[$1] = 1
        }
    ' "$1"
}
