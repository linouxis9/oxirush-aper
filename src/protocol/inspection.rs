//! The macros that write the module `inspect` of a protocol crate.

/// Returns the functions that read and write the tree of a type.
#[doc(hidden)]
#[macro_export]
// A protocol calls it in its crate, whose `inspect` module `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __typed {
    ($type:ty) => {{
        // The row of the type in the table of the types, found once.
        static ROW: ::std::sync::OnceLock<usize> = ::std::sync::OnceLock::new();
        // A type that borrows nothing leaves the lifetime without a use.
        #[allow(clippy::needless_lifetimes)]
        fn decode<'a>(raw: &'a [u8]) -> Result<$crate::inspect::Decoded, $crate::Error> {
            let row = *ROW.get_or_init(crate::inspect::row::<$type>);
            crate::inspect::__decode_typed::<$type>(raw, row)
        }
        #[allow(clippy::needless_lifetimes)]
        fn encode<'a>(value: &'a $crate::json::Value) -> Result<Vec<u8>, $crate::Error> {
            let row = *ROW.get_or_init(crate::inspect::row::<$type>);
            crate::inspect::__encode_typed(row, value)
        }
        #[allow(clippy::needless_lifetimes, clippy::extra_unused_lifetimes)]
        fn row<'a>() -> usize {
            *ROW.get_or_init(crate::inspect::row::<$type>)
        }
        $crate::inspect::Typed {
            decode,
            encode,
            row,
        }
    }};
}

/// Takes the fields of a protocol that contain an encoded type, each with its type. A
/// field that can contain several types has only its name.
#[doc(hidden)]
#[macro_export]
macro_rules! __transfers {
    ($($field:literal $($transfer:path)?;)*) => {
        pub(crate) const TRANSFER_FIELDS: &[&str] = &[$($field,)*];
        #[allow(clippy::match_single_binding)]
        pub(crate) fn transfer(field: &str) -> Result<$crate::inspect::Typed, $crate::Error> {
            match field {
                $($($field => Ok($crate::__typed!($transfer)),)?)*
                _ => Err($crate::Error::new($crate::ErrorKind::Value, format!(
                    "{PROTOCOL} has several types for {field}, or none: it is read and \
                     written as its octets"
                ))),
            }
        }
    };
}

/// Takes the extensions of each type: the identifier, the criticality and the presence
/// of each IE.
#[doc(hidden)]
#[macro_export]
macro_rules! __extension_sets {
    ($($extended:literal [$($ie:literal $criticality:ident $presence:ident),*];)*) => {
        pub(crate) const EXTENSION_SETS: $crate::inspect::ExtensionSets = &[$(($extended, &[$((
            $ie,
            $crate::__criticality!($criticality),
            $crate::__presence!($presence),
        )),*])),*];
    };
}

/// Takes the IEs whose octets contain a type that only the text of the specification
/// names. After `of`, it takes those that contain a type of another protocol.
#[doc(hidden)]
#[macro_export]
macro_rules! __carried {
    ($($id:literal $name:literal $carried:path;)* $(of $protocol:literal $fid:literal $fname:literal;)*) => {
        pub(crate) const CARRIED: &[(u16, &str, &str)] =
            &[$(($id, $name, stringify!($carried)),)*];
        pub(crate) const FOREIGN: &[(u16, &str, &str)] = &[$(($fid, $fname, $protocol),)*];
        pub(crate) fn carried(name: &str) -> Option<$crate::inspect::Typed> {
            $(if $crate::inspect::same_name($name, name) {
                return Some($crate::__typed!($carried));
            })*
            None
        }
    };
}

/// Writes the module `inspect` of a protocol crate.
///
/// It takes the module of the types, the type of the PDU, and a message that has only a
/// container of protocol IEs.
#[doc(hidden)]
#[macro_export]
// A protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __inspect {
    (bindings $bindings:ident, pdu $pdu:ident, any $any:ty) => {
        use std::sync::LazyLock;

        use $crate::inspect::{self as shared, Protocol};
        pub(crate) use $crate::inspect::{Kind, Shape, same_name};
        use $crate::{AsnType, Decode, Encode};

        use crate::Error;
        // The name of the protocol, the first segment of the paths of the IEs of the message of
        // a PDU, and what the ASN.1 says of the messages, the IEs and the types.
        use crate::inspect_registry::{
            CARRIED, EXTENSION_SETS, FOREIGN, IE_HASH, IE_NAMES, IE_TYPES, ITEM_CRITICALITIES,
            MESSAGES, PROTOCOL, ROOT, SCHEMA, TRANSFER_FIELDS, TYPE_HASH,
        };
        // The type that an IE of an extension container has where its identifier alone does not
        // say it: the one that the type which the container extends gives it.
        use crate::registry::EXTENSION_TYPES;
        // The lists of single containers and the transfers of protocol IEs, with their object
        // sets.
        use crate::registry::{KEY_IES, LISTS, TRANSFERS};
        /// A tree: the JSON value of `oxirush-utils`.
        pub use $crate::json::Value;

        // A PDU uses the protocol's message and IE names, including
        // repeated or unknown IEs in the order in which they appeared.
        impl $crate::json::Tree for crate::$bindings::$pdu<'_> {
            const NAME: &'static str = <Self as $crate::AsnType>::NAME;

            fn to_tree(&self) -> Value {
                crate::$bindings::$pdu::to_tree(self)
            }

            fn from_tree(
                value: &Value,
                reading: &mut $crate::json::Reading,
            ) -> Result<Self, $crate::json::Refused> {
                crate::$bindings::$pdu::from_tree(value).map_err(|error| {
                    use oxirush_utils::tree::ErrorKind;
                    let kind = match error.kind() {
                        $crate::ErrorKind::UnknownMessage | $crate::ErrorKind::UnknownIe => {
                            ErrorKind::NoSuchMember
                        }
                        $crate::ErrorKind::Limit => ErrorKind::Limit,
                        $crate::ErrorKind::Path => ErrorKind::Path,
                        _ => ErrorKind::Value,
                    };
                    reading.refuse(kind, error.to_string())
                })
            }
        }

        // The index in `IE_NAMES` of each identifier.
        const IE_INDEX: [u16; IE_NAMES[IE_NAMES.len() - 1].0 as usize + 1] =
            shared::schema::ie_index(IE_NAMES);

        pub(crate) static TABLES: Protocol = Protocol {
            name: PROTOCOL,
            root: ROOT,
            schema: SCHEMA,
            messages: MESSAGES,
            ie_names: IE_NAMES,
            ie_index: &IE_INDEX,
            containers: shared::schema::containers(SCHEMA),
            ie_types: IE_TYPES,
            extension_types: EXTENSION_TYPES,
            extension_sets: EXTENSION_SETS,
            carried: CARRIED,
            foreign: FOREIGN,
            item_criticalities: ITEM_CRITICALITIES,
            keys: KEY_IES,
            lists: LISTS,
            transfers: TRANSFERS,
            ie_id,
            kind_of,
            enumerated,
            ie_typed: crate::inspect_registry::ie,
            extension_typed: crate::registry::extension,
            ie_contents: crate::inspect_registry::ie_contents,
            type_form,
            transfer_fields: TRANSFER_FIELDS,
            transfer_typed: crate::inspect_registry::transfer,
            carried_typed: crate::inspect_registry::carried,
            any_message,
        };

        // The letters and digits of a name, in lower case.
        fn letters(name: &str) -> impl Iterator<Item = u8> + '_ {
            let letters = name.bytes().filter(u8::is_ascii_alphanumeric);
            letters.map(|letter| letter.to_ascii_lowercase())
        }

        // The identifier of the IE with this name. Only letters and digits are compared,
        // without case.
        pub(crate) fn ie_id(name: &str) -> Option<u16> {
            // The letters of the name, on the stack for a name of the length that an IE has:
            // the longest has 51 of them.
            let mut short = [0; 64];
            if name.len() > short.len() {
                let long: Vec<u8> = letters(name).collect();
                return found_ie(&long);
            }
            // Each byte is written, and the next one over it when it is no letter.
            let mut length = 0;
            for byte in name.bytes() {
                short[length] = byte.to_ascii_lowercase();
                length += usize::from(byte.is_ascii_alphanumeric());
            }
            found_ie(&short[..length])
        }

        fn found_ie(letters: &[u8]) -> Option<u16> {
            IE_HASH.find(letters).map(|at| IE_NAMES[at].0)
        }

        // The row of a type in `SCHEMA`.
        fn row_of(name: &str) -> Option<usize> {
            TYPE_HASH.find(name.as_bytes())
        }

        // The members or the items of a type. `None` for a type without any, such as an
        // ENUMERATED.
        fn kind_of(name: &str) -> Option<&'static Kind> {
            KINDS[row_of(name)?].as_ref()
        }

        // The result of `kind_of`, by row.
        static KINDS: LazyLock<Vec<Option<Kind>>> = LazyLock::new(|| shared::kinds(&TABLES));

        // The readable form of a type such as an address.
        fn type_form(name: &str) -> Option<Form> {
            match SCHEMA[row_of(name)?].kind {
                shared::schema::Kind::Alias { form, .. } => form,
                _ => None,
            }
        }

        // The names of the values of an ENUMERATED.
        fn enumerated(name: &str) -> Option<&'static [&'static str]> {
            match SCHEMA[row_of(name)?].kind {
                shared::schema::Kind::Enumerated { names, .. } => Some(names),
                _ => None,
            }
        }

        /// Returns the values at `path` in the tree of a PDU.
        ///
        /// The result is empty if the message does not have the IE, or if a value does
        /// not have the optional member. See [Paths](self#paths).
        ///
        /// # Errors
        ///
        /// `path` has a name that the type cannot have. The error lists the names that
        /// it can have.
        pub fn select<'a>(
            tree: &'a Value,
            path: &(impl oxirush_utils::tree::AsPath + ?Sized),
        ) -> Result<Vec<&'a Value>, Error> {
            shared::select(&TABLES, tree, path)
        }

        /// Checks that `path` can select a value in a message of this type.
        ///
        /// Use it to check a path before there is a message. `message` is the name of
        /// the message, such as `UEContextReleaseRequest`. Only letters and digits are
        /// compared, without case.
        ///
        /// Three things are not checked: a path under an IE of an unknown identifier
        /// (`@id=N`), a path into the octets of an unknown type, and whether a list is
        /// long enough for a position.
        ///
        /// # Errors
        ///
        /// - There is no message of this name.
        /// - The message cannot have the IE, or its value cannot have the member.
        pub fn check_path(message: &str, path: &str) -> Result<(), Error> {
            shared::check_path(&TABLES, message, path)
        }

        /// Returns the names that the value at `path` can have, if its type is an
        /// ENUMERATED.
        ///
        /// The names are those of the specification, in its order. Returns `None` for a
        /// value of another type, or of an unknown one.
        ///
        /// # Errors
        ///
        /// Those of [`check_path`].
        pub fn enumerated_at(
            message: &str,
            path: &str,
        ) -> Result<Option<&'static [&'static str]>, Error> {
            shared::enumerated_at(&TABLES, message, path)
        }

        /// Returns every value of the tree of a PDU, with its path.
        ///
        /// A list of plain values is one value. An IE is named by its position if the
        /// message has it twice. A value that is nested deeper than 64 levels is
        /// returned whole, at the deepest path.
        pub fn paths(tree: &Value) -> Vec<(String, Value)> {
            shared::paths(&TABLES, tree)
        }

        /// Sets the value at `path` in the tree of a PDU.
        ///
        /// - `null` removes an optional member.
        /// - An alternative of a CHOICE replaces the present one.
        /// - An IE may also be written as octets: `{"octets": "…"}`.
        ///
        /// [`insert`] adds an IE that the message does not have.
        ///
        /// The value is not checked. `from_tree` reports a wrong one.
        ///
        /// # Errors
        ///
        /// - `path` selects nothing.
        /// - The type cannot have the name, or always has the member that `null`
        ///   removes.
        ///
        /// After an error, the tree is unchanged.
        pub fn set(
            tree: &mut Value,
            path: &(impl oxirush_utils::tree::AsPath + ?Sized),
            value: Value,
        ) -> Result<(), Error> {
            shared::set(&TABLES, tree, path, value)
        }

        /// Removes the values at `path` from the tree of a PDU: IEs, members or items of
        /// a list.
        ///
        /// # Errors
        ///
        /// - `path` selects nothing.
        /// - The type always has the member.
        pub fn remove(
            tree: &mut Value,
            path: &(impl oxirush_utils::tree::AsPath + ?Sized),
        ) -> Result<(), Error> {
            shared::remove(&TABLES, tree, path)
        }

        /// Adds a value to a list in the tree of a PDU.
        ///
        /// The value goes before each item that `path` selects, or to the end if `path`
        /// ends with `-`. An IE is written `{"NAME": value}`, with a `"criticality"` if
        /// it is not that of the specification.
        ///
        /// # Errors
        ///
        /// `path` is not in a list.
        pub fn insert(
            tree: &mut Value,
            path: &(impl oxirush_utils::tree::AsPath + ?Sized),
            value: Value,
        ) -> Result<(), Error> {
            shared::insert(&TABLES, tree, path, value)
        }

        // What the tree of a type takes, by row.
        static TAKES: LazyLock<Vec<&'static oxirush_utils::tree::Takes>> =
            LazyLock::new(|| shared::takes(&TABLES));

        /// Returns the type of the value at `path`: its name and what its tree takes.
        ///
        /// `path` starts at an IE, such as `/ngap/Cause`. It takes the name of the IE,
        /// not its number or its position. For a transfer and an extension container,
        /// the result has the IEs that it can have.
        ///
        /// # Errors
        ///
        /// `path` does not start at an IE, or has a name that the type cannot have.
        pub fn at(path: &str) -> Result<shared::At, Error> {
            shared::at(&TABLES, &TAKES, path)
        }

        /// Returns the tree of `octets`, the encoding of the value at `path`.
        ///
        /// # Errors
        ///
        /// - Those of [`at`].
        /// - `octets` are not a value of the type.
        pub fn tree_at(path: &str, octets: &[u8]) -> Result<Value, Error> {
            shared::tree_at(&TABLES, &at(path)?, octets)
        }

        // For `oxirush_aper::__inspect_tests!`.
        #[doc(hidden)]
        pub fn __tables() -> &'static Protocol {
            &TABLES
        }

        // The functions of the message of an unknown procedure: a container of protocol
        // IEs.
        pub(crate) fn any_message() -> Typed {
            $crate::__typed!($any)
        }

        // The row of the type `T` in the table of the types.
        pub(crate) fn row<T: AsnType>() -> usize {
            let row = $crate::inspect::schema::position(crate::inspect_registry::SCHEMA, T::NAME);
            row.unwrap_or_else(|| {
                panic!("{} is a type of the bindings, which the table has", T::NAME)
            })
        }

        // The tree of a value of the type `T`, whether the value encodes to the same
        // octets, and if not, why. The octets differ if they have additions of a later
        // version or are not canonical.
        pub(crate) fn __decode_typed<'a, T>(
            raw: &'a [u8],
            row: usize,
        ) -> Result<$crate::inspect::Decoded, Error>
        where
            T: Decode<'a> + Encode + AsnType,
        {
            let read: Result<T, Error> = $crate::decode(raw);
            let walked = |read: bool| {
                let walked =
                    $crate::inspect::schema::tree(crate::inspect_registry::SCHEMA, row, raw);
                // The walker and the typed decoder read the same octets as values.
                debug_assert_eq!(
                    walked.is_ok(),
                    read,
                    "{} {}",
                    T::NAME,
                    $crate::json::hex(raw)
                );
                walked
            };
            let value = match read {
                Ok(value) => value,
                Err(error) => {
                    #[cfg(debug_assertions)]
                    let _ = walked(false);
                    return Err(error);
                }
            };
            let exact = $crate::encode(&value).is_ok_and(|octets| octets == raw);
            // Octets that do not come back are read again by the reader of the one encoding,
            // which says what of them is in another form.
            let refused = match exact {
                true => None,
                false => $crate::decode_strict::<T>(raw).err(),
            };
            Ok((walked(true)?, exact, refused))
        }

        // Encodes a tree as the type of this row.
        pub(crate) fn __encode_typed(row: usize, value: &Value) -> Result<Vec<u8>, Error> {
            $crate::inspect::schema::write(crate::inspect_registry::SCHEMA, row, value)
        }

        /// Returns the tree of a value, as the tree of a PDU shows it.
        ///
        /// # Errors
        ///
        /// The value is outside a constraint of its type.
        pub fn value_tree<T: Encode + AsnType>(value: &T) -> Result<Value, Error> {
            let octets = $crate::encode(value)?;
            $crate::inspect::schema::tree(crate::inspect_registry::SCHEMA, row::<T>(), &octets)
        }

        /// Reads a value from its tree. [`value_tree`] returns such a tree.
        ///
        /// `T` is a type without a lifetime, such as `TAI`. Read a message with
        /// `from_tree` of the PDU.
        ///
        /// # Errors
        ///
        /// The tree is not a value of the type. The error has the path in the tree.
        pub fn value_from_tree<T: for<'a> Decode<'a> + AsnType>(tree: &Value) -> Result<T, Error> {
            let octets = __encode_typed(row::<T>(), tree)?;
            $crate::decode(&octets)
        }

        pub(crate) use $crate::inspect::Form;

        pub(crate) use $crate::inspect::Typed;

        /// Decodes octets inside the tree of a PDU.
        ///
        /// The specification names the type of some octets only in its text, such as
        /// those of the transparent container of a handover. `to_tree` leaves them as
        /// octets. `path` ends with, or goes through, the name of the type. See [Octets
        /// that contain a type](self#octets-that-contain-a-type).
        ///
        /// Afterwards, [`select`], [`paths`] and the edits read the decoded value, and
        /// `from_tree` of the PDU encodes it. A path without the name of such a type
        /// changes nothing.
        ///
        /// # Errors
        ///
        /// The type cannot have a name in `path`. The tree is then unchanged.
        ///
        /// Octets that do not decode are no error. They become `{"octets": "…"}` under
        /// the name of the type.
        pub fn open(
            tree: &mut Value,
            path: &(impl oxirush_utils::tree::AsPath + ?Sized),
        ) -> Result<(), Error> {
            shared::open(&TABLES, tree, path)
        }

        /// Lets the other protocol crate decode the containers of this protocol.
        ///
        /// A handover between 5GS and EPS puts a container of one protocol into a
        /// message of the other. Without this call, the values inside it cannot be read.
        ///
        /// Call it once when the program starts. More calls do nothing.
        pub fn register() {
            shared::register(&TABLES);
        }

        /// Converts a tree in the JSON Encoding Rules (ITU-T X.697), as pycrate writes
        /// it, to a tree of this crate. The tests read their reference with it.
        #[doc(hidden)]
        pub fn __tree_of_jer(view: &Value) -> Result<Value, Error> {
            shared::tree_of_jer(&TABLES, view)
        }
    };
}
