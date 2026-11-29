# The other protocol crate of the tests of a protocol crate, as the [patch.crates-io] of
# its manifest names it: oxirush-ngap or oxirush-s1ap at a revision of its repository,
# which crates.io does not have while it is not a release. package.sh and
# workspace_member.sh take it from here, so that the package alone and a larger
# workspace build the tests with the revision that the repository builds them with.
#
#     . "$(dirname "$0")/other_protocol.sh"
#     other_protocol Cargo.toml    # prints NAME URL REVISION, a line for each
other_protocol() {
    awk '
        /^\[/ { patches = ($0 == "[patch.crates-io]"); next }
        patches && /^oxirush-(ngap|s1ap) = \{ git = "[^"]+", rev = "[0-9a-f]+" \}$/ {
            split($0, field, "\"")
            print $1, field[2], field[4]
        }
    ' "$1"
}
