//! The macros of the protocol crates, written once: the registry of a protocol calls those
//! that write its types from its lists, and the public macros of a protocol crate, as
//! `build_ngap!`, call the others with the path of the crate, the module of its bindings and
//! their own name. None is called otherwise, and all are hidden from the documentation.

/// The procedures of a protocol, which its `src/registry.rs` lists from the ASN.1: the
/// code, the name and the criticality of each, then for each of its messages the
/// direction, the kind, the name that ASN.1 gives it, its type and the IEs of its object
/// set, each with its identifier, its criticality and its presence. A message that has no
/// container of protocol IEs, as a private message, has no object set.
///
/// The type of the message that the macros build, the kinds of a PDU, the messages whose protocol IEs a PDU gives and,
/// with the `inspect` feature, the messages of a view and of a tree, the IEs that each can
/// have and the criticality that ASN.1 assigns all come from these lines. The type of a
/// message is written with the lifetime `'a`, which the macro declares where it names the
/// type.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __procedures {
    (protocol $protocol:ident $protocol_name:literal, bindings $bindings:ident, pdu $pdu:ident,
        kind $kind:ident;
    $($code:literal $procedure:ident $criticality:ident {
        $(InitiatingMessage $initiating:ident $initiating_name:literal
            $([$($initiating_ie:literal $initiating_criticality:ident
                $initiating_presence:ident),*])?;)?
        $(SuccessfulOutcome $successful:ident $successful_name:literal
            $([$($successful_ie:literal $successful_criticality:ident
                $successful_presence:ident),*])?;)?
        $(UnsuccessfulOutcome $unsuccessful:ident $unsuccessful_name:literal
            $([$($unsuccessful_ie:literal $unsuccessful_criticality:ident
                $unsuccessful_presence:ident),*])?;)?
    })*) => {
        /// The message of a PDU, which says its direction and its procedure: each variant
        /// is one message, by the name of its type.
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum $kind {
            $($(#[doc = concat!("`", $initiating_name, "`.")] $initiating,)?)*
            $($(#[doc = concat!("`", $successful_name, "`.")] $successful,)?)*
            $($(#[doc = concat!("`", $unsuccessful_name, "`.")] $unsuccessful,)?)*
            /// A procedure that the specification does not have in that direction, which
            /// is the one that `direction()` of the PDU gives.
            Other { direction: $crate::Direction, procedure_code: u8 },
        }

        impl $kind {
            #[doc = concat!("Return this kind's ", $protocol_name, " procedure code.")]
            pub fn procedure_code(&self) -> u8 {
                match self {
                    $(
                        $(Self::$initiating => $code,)?
                        $(Self::$successful => $code,)?
                        $(Self::$unsuccessful => $code,)?
                    )*
                    Self::Other { procedure_code, .. } => *procedure_code,
                }
            }

            /// The initiating message of the procedure of a successful or an unsuccessful
            /// outcome, which the outcome answers. `None` for an initiating message, which
            /// answers none, and for a procedure that the specification does not have.
            pub const fn initiating(&self) -> Option<Self> {
                let procedure_code = match self {
                    $($(Self::$successful => $code,)?)*
                    $($(Self::$unsuccessful => $code,)?)*
                    _ => return None,
                };
                match procedure_code {
                    $($($code => Some(Self::$initiating),)?)*
                    _ => None,
                }
            }
        }

        // The type of each message is a message, and no other type is one.
        $($(
            $crate::__message!(crate::$protocol, $bindings, Initiating, $code,
                crate::$bindings::$initiating<'a> $([$($initiating_ie),*])?);
        )?)*
        $($(
            $crate::__message!(crate::$protocol, $bindings, Successful, $code,
                crate::$bindings::$successful<'a> $([$($successful_ie),*])?);
        )?)*
        $($(
            $crate::__message!(crate::$protocol, $bindings, Unsuccessful, $code,
                crate::$bindings::$unsuccessful<'a> $([$($unsuccessful_ie),*])?);
        )?)*

        impl crate::$bindings::$pdu<'_> {
            /// The message of this PDU, by the name of its type, or the direction and the
            /// procedure code of a procedure that the specification does not have in that
            /// direction.
            pub fn kind(&self) -> $kind {
                let procedure_code = self.procedure_code();
                let kind = match self {
                    Self::initiatingMessage(_) => match procedure_code {
                        $($($code => Some($kind::$initiating),)?)*
                        _ => None,
                    },
                    Self::successfulOutcome(_) => match procedure_code {
                        $($($code => Some($kind::$successful),)?)*
                        _ => None,
                    },
                    Self::unsuccessfulOutcome(_) => match procedure_code {
                        $($($code => Some($kind::$unsuccessful),)?)*
                        _ => None,
                    },
                };
                let direction = self.direction();
                kind.unwrap_or($kind::Other { direction, procedure_code })
            }
        }

        /// The object set of each message: the direction and the procedure code of its
        /// PDU, the name that ASN.1 gives it, the criticality of its procedure, and the IEs
        /// that its container of protocol IEs can have, in the order of the set.
        pub(crate) const OBJECT_SETS: &[$crate::protocol::ObjectSet] = &[
            $($($crate::protocol::ObjectSet {
                direction: $crate::Direction::Initiating,
                procedure_code: $code,
                name: $initiating_name,
                criticality: $crate::__criticality!($criticality),
                ies: $crate::__object_set!($bindings $([$(
                    $initiating_ie $initiating_criticality $initiating_presence
                ),*])?),
            },)?)*
            $($($crate::protocol::ObjectSet {
                direction: $crate::Direction::Successful,
                procedure_code: $code,
                name: $successful_name,
                criticality: $crate::__criticality!($criticality),
                ies: $crate::__object_set!($bindings $([$(
                    $successful_ie $successful_criticality $successful_presence
                ),*])?),
            },)?)*
            $($($crate::protocol::ObjectSet {
                direction: $crate::Direction::Unsuccessful,
                procedure_code: $code,
                name: $unsuccessful_name,
                criticality: $crate::__criticality!($criticality),
                ies: $crate::__object_set!($bindings $([$(
                    $unsuccessful_ie $unsuccessful_criticality $unsuccessful_presence
                ),*])?),
            },)?)*
        ];

        /// Where each message is in the object sets, by its direction and its procedure code.
        pub(crate) const OBJECT_SET_INDEX: [[u16; 256]; 3] =
            $crate::protocol::__object_set_index(OBJECT_SETS);

        /// The messages, as the inspection reads them: the object set of each, the
        /// functions of its type and the path of its type, in the order of the sets.
        #[cfg(feature = "inspect")]
        pub(crate) const MESSAGES: &[$crate::inspect::Message] = &[
            $($((
                $crate::__set_of!(Initiating, $code),
                || $crate::__typed!(crate::$bindings::$initiating<'a>),
                stringify!($initiating),
            ),)?)*
            $($((
                $crate::__set_of!(Successful, $code),
                || $crate::__typed!(crate::$bindings::$successful<'a>),
                stringify!($successful),
            ),)?)*
            $($((
                $crate::__set_of!(Unsuccessful, $code),
                || $crate::__typed!(crate::$bindings::$unsuccessful<'a>),
                stringify!($unsuccessful),
            ),)?)*
        ];
    };
}

/// The traits of one message of a protocol, of a direction and a procedure code, and its
/// readers of IEs: of a container of protocol IEs when its object set is listed, and of a
/// private message otherwise.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __message {
    ($protocol:path, $bindings:ident, $direction:ident, $code:literal, $type:ty) => {
        $crate::__message!(@traits $protocol, $bindings, $direction, $code, $type, false);
        impl<'a> $crate::protocol::Container<'a> for $type {
            const __OF_PROTOCOL_IES: bool = false;
            const __IES: &'static [(u16, $crate::Criticality, $crate::Presence)] = &[];
            fn __fields<'s>(&'s self) -> &'s [crate::$bindings::ProtocolIEField<'s>] {
                &[]
            }
        }
    };
    ($protocol:path, $bindings:ident, $direction:ident, $code:literal, $type:ty
        [$($ie:literal),*]) => {
        $crate::__message!(@traits $protocol, $bindings, $direction, $code, $type, true);
        impl<'a> $crate::protocol::Container<'a> for $type {
            const __OF_PROTOCOL_IES: bool = true;
            const __IES: &'static [(u16, $crate::Criticality, $crate::Presence)] =
                match $crate::__set_of!($direction, $code).ies {
                    Some(ies) => ies,
                    None => &[],
                };
            #[inline]
            fn __fields<'s>(&'s self) -> &'s [crate::$bindings::ProtocolIEField<'s>] {
                &self.protocol_ies.0
            }
        }
        $crate::__readers!($protocol, "message", $type);
    };
    (@traits $protocol:path, $bindings:ident, $direction:ident, $code:literal, $type:ty,
        $of_protocol_ies:literal) => {
        impl<'a> $crate::protocol::InProtocol for $type {
            type Protocol = $protocol;
        }
        impl<'a> $crate::protocol::Message<'a> for $type {
            const DIRECTION: $crate::Direction = $crate::Direction::$direction;
            const PROCEDURE_CODE: u8 = $code;
            const CRITICALITY: $crate::Criticality =
                $crate::__set_of!($direction, $code).criticality;
        }
    };
}

/// The readers of the IEs of a message or of a transfer of a protocol: `ies`, `ie` and
/// `items`, of what `what` names.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __readers {
    ($protocol:path, $what:literal, $type:ty) => {
        impl<'a> $type {
            #[doc = concat!(
                "Every occurrence of the IE `T` in this ", $what, ", in its order, each decoded \
                 as the type of `T`: an error of the kind `UndecodableIe` for one that does \
                 not decode. The IEs of other identifiers are passed over, and not decoded."
            )]
            #[inline]
            pub fn ies<T: $crate::protocol::Ie<Protocol = $protocol>>(
                &self,
            ) -> $crate::protocol::Ies<'_, T> {
                let fields = $crate::protocol::Container::__fields(self);
                let name = <Self as $crate::AsnType>::NAME;
                $crate::protocol::Source::__of_fields(name, fields).ies::<T>()
            }

            #[doc = concat!(
                "The first occurrence of the IE `T` in this ", $what, ", decoded as the type \
                 of `T`; `None` when it does not have it. `check()` of a PDU reports an IE \
                 that a message has twice, and [`ies`](Self::ies) gives each occurrence."
            )]
            #[inline]
            pub fn ie<T: $crate::protocol::Ie<Protocol = $protocol>>(
                &self,
            ) -> Option<Result<T::Value<'_>, $crate::Error>> {
                self.ies::<T>().next()
            }

            #[doc = concat!(
                "Iterates over the items of the first list `L` in this ", $what, ".\n\n\
                 Each item is read in the octets of the list, and the list is not built. The \
                 iterator is empty when there is no such list. An item of another IE is \
                 skipped, or is an error when its criticality is `reject`."
            )]
            #[inline]
            pub fn items<L: $crate::protocol::List<Protocol = $protocol>>(
                &self,
            ) -> $crate::protocol::Items<'_, L::Item> {
                let fields = $crate::protocol::Container::__fields(self);
                let name = <Self as $crate::AsnType>::NAME;
                $crate::protocol::items_of_fields::<L>(name, fields)
            }

            #[doc = concat!(
                "Make the value that `value` converts into the value of the first occurrence \
                 of the IE `T` in this ", $what, ", which keeps its criticality and its place: \
                 `false` when it has none, which [`ie`](Self::ie) tells.\n\n\
                 # Errors\n\n\
                 An error of the kind `Encode` for a value that does not encode."
            )]
            pub fn set_ie<'v, T: $crate::protocol::Ie<Protocol = $protocol>>(
                &mut self,
                value: impl Into<T::Value<'v>>,
            ) -> Result<bool, $crate::Error> {
                $crate::protocol::__set_ie::<T, _>(&mut self.protocol_ies.0, &value.into())
            }

            #[doc = concat!(
                "Changes the value of the IE `T` in this ", $what, ", or adds the IE.\n\n\
                 An IE that the ", $what, " has keeps its criticality and its place. One that it \
                 does not have gets the criticality that the specification assigns it, and the \
                 place that the specification gives it.\n\n\
                 # Errors\n\n\
                 - `Argument`: the specification gives this ", $what, " no such IE.\n\
                 - `Encode`: the value does not encode."
            )]
            pub fn put_ie<'v, T: $crate::protocol::Ie<Protocol = $protocol>>(
                &mut self,
                value: impl Into<T::Value<'v>>,
            ) -> Result<(), $crate::Error> {
                $crate::protocol::__put_ie::<T, _>(
                    <Self as $crate::AsnType>::NAME,
                    <Self as $crate::protocol::Container>::__IES,
                    &mut self.protocol_ies.0,
                    &value.into(),
                )
            }
        }
    };
}

/// The transfers of a protocol whose octets hold a container of protocol IEs, which its
/// `src/registry.rs` lists from the ASN.1: the name that ASN.1 gives each, its type in the
/// bindings, and the IEs of its object set, each with its identifier, its criticality and
/// its presence.
///
/// The macros read and build the IEs of a transfer as they do those of a message, with
/// the criticality that its object set assigns; each transfer has the readers of a
/// message, and `check` and `check_structure`, which compare the octets of a transfer
/// with its object set. With the `inspect` feature, the trees of a transfer take the
/// criticality of each of its IEs from these lines.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __transfer_sets {
    (protocol $protocol:ident, bindings $bindings:ident;
    $($name:literal $type:ident [$($ie:literal $criticality:ident $presence:ident),*];)*) => {
        $(
            impl $crate::protocol::InProtocol for crate::$bindings::$type<'_> {
                type Protocol = crate::$protocol;
            }
            impl<'a> $crate::protocol::Container<'a> for crate::$bindings::$type<'a> {
                const __OF_PROTOCOL_IES: bool = true;
                const __IES: &'static [(u16, $crate::Criticality, $crate::Presence)] = &[$((
                    $ie,
                    $crate::__criticality!($criticality),
                    $crate::__presence!($presence),
                )),*];
                #[inline]
                fn __fields<'s>(&'s self) -> &'s [crate::$bindings::ProtocolIEField<'s>] {
                    &self.protocol_ies.0
                }
            }
            impl<'a> $crate::protocol::Transfer<'a> for crate::$bindings::$type<'a> {}
            $crate::__readers!(crate::$protocol, "transfer", crate::$bindings::$type<'a>);
            impl crate::$bindings::$type<'_> {
                #[doc = concat!(
                    "How the ", $name, " that `octets` hold deviates from its object set, \
                     the value of each IE included: as `check()` of a PDU compares a message \
                     with its own, without the criticality of a procedure, which a transfer \
                     has none of. The list is empty for a transfer that is constructed as \
                     the specification has a sender construct it.\n\n\
                     # Errors\n\n\
                     An error of the kind `Decode` when the octets are not a container of \
                     protocol IEs."
                )]
                pub fn check(
                    octets: &[u8],
                ) -> Result<Vec<$crate::check::Deviation<crate::$protocol>>, $crate::Error> {
                    $crate::protocol::check_transfer::<Self>(octets)
                }

                #[doc = concat!(
                    "How the ", $name, " that `octets` hold deviates from its object set, \
                     in its container alone: the presence, the order, the repetition and the \
                     criticality of its IEs, whose values are not decoded, as \
                     `check_structure()` of a PDU has them.\n\n\
                     # Errors\n\n\
                     An error of the kind `Decode` when the octets are not a container of \
                     protocol IEs."
                )]
                pub fn check_structure(
                    octets: &[u8],
                ) -> Result<Vec<$crate::check::Deviation<crate::$protocol>>, $crate::Error> {
                    $crate::protocol::check_transfer_structure::<Self>(octets)
                }
            }
        )*

        /// The transfers of protocol IEs: the name that ASN.1 gives each, the name of its
        /// type in the bindings, and the IEs of its object set.
        #[cfg(feature = "inspect")]
        pub(crate) const TRANSFERS: &[$crate::inspect::Transfer] = &[$((
            $name,
            stringify!($type),
            <crate::$bindings::$type<'static> as $crate::protocol::Container<'static>>::__IES,
        ),)*];
    };
}

/// The IEs of an object set, each as its identifier, the criticality that the set
/// assigns it and its presence: none for a message that has no
/// container of protocol IEs.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __object_set {
    ($bindings:ident) => {
        None
    };
    ($bindings:ident [$($id:literal $criticality:ident $presence:ident),*]) => {
        Some(&[$((
            $id,
            $crate::__criticality!($criticality),
            $crate::__presence!($presence),
        )),*])
    };
}

/// Whether an IE of an object set is always there: its `PRESENCE`, as ASN.1 words it.
#[doc(hidden)]
#[macro_export]
macro_rules! __presence {
    (mandatory) => {
        $crate::Presence::Mandatory
    };
    (optional) => {
        $crate::Presence::Optional
    };
    (conditional) => {
        $crate::Presence::Conditional
    };
}

/// The object set of the message of a direction and a procedure code, in the registry of
/// the protocol whose crate calls it: a constant.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __set_of {
    ($direction:ident, $code:literal) => {
        &crate::registry::OBJECT_SETS[crate::registry::OBJECT_SET_INDEX
            [$crate::Direction::$direction as usize][$code]
            as usize]
    };
}

/// The IEs of a protocol, which its `src/registry.rs` lists from the ASN.1: the identifier,
/// the name that ASN.1 gives it and the type of each, the type that its octets contain,
/// then the names that the macros take it by: its own, then those of its type. An IE that
/// a value holds alone, in a single container, has its criticality after its identifier
/// when its object sets give it one. An IE whose value is a list of single containers has
/// the identifier of its item and the size of the list in parentheses after its type. An IE
/// that holds a key is marked `@ key`. An IE of an extension container that has the type
/// which the type that it extends gives it has its types in brackets after `where`, each
/// with the types that it extends so.
///
/// The marker type of each IE, by the names that the macros take it by, and, with the
/// `inspect` feature, the names and the types of a view and of a tree and the criticality
/// of an IE in a single container all come from these lines. A type that borrows is
/// written with the lifetime `'a`, which the macro declares where it names the type.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __ies {
    (protocol $protocol:ident $protocol_name:literal;
    $($id:literal $($item:ident)? $name:literal $(@ $key:ident)?
        $($ie:ty $(, $contents:ty)? $(=> $own:ident)?)?
        $(where [$($extending:ty: $($extended:ident)+),+])?;
    )*) => {
        /// The IEs of the protocol, one marker type each, by the name that the macros
        /// take, after the identifier that ASN.1 gives it.
        #[allow(non_camel_case_types)]
        pub mod ie {
            $($($(
                #[doc = concat!("The IE ", $name, ", of identifier ", stringify!($id), ".")]
                #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
                pub struct $own;

                impl $crate::protocol::Ie for $own {
                    type Protocol = crate::$protocol;
                    const ID: u16 = $id;
                    const NAME: &'static str = $name;
                    type Value<'a> = $ie;

                    #[inline]
                    fn __owned<'a, 'b>(octets: &'a [u8]) -> Result<Self::Value<'b>, $crate::Error> {
                        // A type that borrows nothing is its own owned value.
                        #[allow(unused_imports)]
                        use $crate::protocol::__IntoOwned as _;
                        $crate::decode::<$ie>(octets).map(|value| value.into_owned())
                    }
                }
            )?)?)*
        }

        /// The identifier of each IE with the name that ASN.1 gives it after `id-`.
        pub(crate) const IE_NAMES: &[(u16, &str)] = &[$(($id, $name),)*];

        /// Decodes `octets` as the type of the IE `id`, and tells what is wrong with them:
        /// see `Protocol::__decodes`.
        #[allow(clippy::type_complexity)]
        pub(crate) fn decodes<'a>(
            id: u16,
            octets: &'a [u8],
            lists: &'a mut $crate::protocol::__Lists,
        ) -> Option<Result<(Option<$crate::Error>, $crate::Faults), $crate::Error>> {
            match id {
                $($(
                    $id => Some($crate::protocol::__deviating::<$ie>(octets, lists)),
                )?)*
                _ => None,
            }
        }

        /// The identifiers of the IEs whose type holds a key, which the list marks:
        /// `Debug` shows the length of the octets of such an IE, and not the octets.
        pub(crate) const KEY_IES: &[u16] = &[$($({ let _ = stringify!($key); $id },)?)*];

        /// The criticality that ASN.1 assigns to each IE that a value holds alone, in a
        /// single container, when its object sets give it one.
        pub(crate) const ITEM_CRITICALITIES: &[(u16, $crate::Criticality)] =
            &[$($(($id, $crate::__criticality!($item)),)?)*];

        /// The path of the type of each IE that has one type, and that of the type that
        /// its octets contain.
        #[cfg(feature = "inspect")]
        pub(crate) const IE_TYPES: &[(u16, &str, &str)] = &[
            $($(($id, stringify!($ie), concat!($(stringify!($contents))?)),)?)*
        ];

        /// The IEs of an extension container that have the type which the type that
        /// they extend gives them: the identifier, the name of a type that is extended
        /// and the path of the type that the IE has there.
        #[cfg(feature = "inspect")]
        pub(crate) const EXTENSION_TYPES: &[(u16, &str, &str)] = &[
            $($($($(($id, stringify!($extended), stringify!($extending)),)+)+)?)*
        ];

        /// The functions of the type of the IE `id` where it extends the type that the
        /// bindings name `extended`; `None` for an IE that has its type whatever it
        /// extends.
        #[cfg(feature = "inspect")]
        #[allow(clippy::match_single_binding)]
        pub(crate) fn extension(id: u16, extended: &str) -> Option<$crate::inspect::Typed> {
            match (id, extended) {
                $($($($(($id, stringify!($extended)) => {
                    Some($crate::__typed!($extending))
                })+)+)?)*
                _ => None,
            }
        }

        #[cfg(feature = "inspect")]
        pub(crate) fn ie(id: u16) -> Result<$crate::inspect::Typed, $crate::Error> {
            match id {
                $($($id => Ok($crate::__typed!($ie)),)?)*
                _ => {
                    // An IE that has a type for each type that it extends has none
                    // elsewhere.
                    let extensions = EXTENSION_TYPES.iter().filter(|(known, ..)| *known == id);
                    let extended: Vec<_> = extensions.map(|(_, extended, _)| *extended).collect();
                    Err($crate::Error::new($crate::ErrorKind::UnknownIe, match extended.is_empty() {
                        true => format!("{} IE {id} is unknown", $protocol_name),
                        false => format!(
                            "{} IE {id} has a type where it extends {}, and none here",
                            $protocol_name,
                            extended.join(", ")
                        ),
                    }))
                }
            }
        }

        #[cfg(feature = "inspect")]
        #[allow(clippy::match_single_binding)]
        pub(crate) fn ie_contents(id: u16) -> Option<$crate::inspect::Typed> {
            match id {
                $($($($id => Some($crate::__typed!($contents)),)?)?)*
                _ => None,
            }
        }
    };
}

/// The lists of single containers of a protocol, one a line in its `src/registry.rs`.
///
/// A line has the type of the list, then the marker type of the IE of its items with the
/// type of its value and its criticality. The lower and the upper bound of the size of the
/// list follow, then the marker types of the IEs whose value is this list.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __lists {
    ($(bindings $bindings:ident;
        $($list:ident $item:ident $value:ty, $criticality:ident $lower:literal $upper:literal
            [$($ie:ident)*];)*)?) => {
        $($(
            impl $crate::protocol::__ListOfIes for crate::$bindings::$list<'_> {
                const __ITEMS: &'static $crate::protocol::__ItemSet =
                    &$crate::protocol::__ItemSet {
                        list: <Self as $crate::AsnType>::NAME,
                        id: <crate::registry::ie::$item as $crate::protocol::Ie>::ID,
                        criticality: $crate::__criticality!($criticality),
                        size: ($lower, $upper),
                    };
            }

            impl<'a> crate::$bindings::$list<'a> {
                #[doc = concat!(
                    "Creates the list of `items`.\n\n\
                     Each item is the IE [`", stringify!($item), "`](crate::ie::",
                    stringify!($item), "), with the criticality `", stringify!($criticality),
                    "` that the specification assigns it in this list.\n\n\
                     # Errors\n\n\
                     An error of the kind `Encode` for an item that does not encode."
                )]
                pub fn from_items(
                    items: impl IntoIterator<Item = $value>,
                ) -> Result<Self, $crate::Error> {
                    $crate::protocol::__items_of::<Self, crate::registry::ie::$item>(items)
                        .map(Self)
                }

                #[doc = concat!(
                    "Iterates over the items of the list, each decoded as the IE [`",
                    stringify!($item), "`](crate::ie::", stringify!($item), ").\n\n\
                     An item of another IE is skipped, or is an error when its criticality \
                     is `reject`."
                )]
                pub fn items(
                    &self,
                ) -> $crate::protocol::Items<'_, crate::registry::ie::$item> {
                    $crate::protocol::__items_of_list::<Self, crate::registry::ie::$item>(&self.0)
                }
            }

            $(impl $crate::protocol::List for crate::registry::ie::$ie {
                type Item = crate::registry::ie::$item;
                const __ITEMS: &'static $crate::protocol::__ItemSet =
                    <crate::$bindings::$list<'static> as $crate::protocol::__ListOfIes>::__ITEMS;
            })*
        )*)?

        /// The object set of the items of each list, by the name of its type.
        #[cfg(feature = "inspect")]
        pub(crate) const LISTS: &[(&str, &$crate::protocol::__ItemSet)] = &[$($((
            stringify!($list),
            <crate::$bindings::$list<'static> as $crate::protocol::__ListOfIes>::__ITEMS,
        ),)*)?];
    };
}

/// The marker type of a protocol and what the readers of `oxirush_aper::protocol` take of
/// its bindings: its PDU, the IE of a container, its criticality, and the types that its
/// deviations are told with. `triggering` names the alternatives of the `TriggeringMessage`
/// of the protocol, in the order of the directions.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __protocol {
    (protocol $protocol:ident $protocol_name:literal, bindings $bindings:ident, pdu $pdu:ident,
        triggering $initiating:ident $successful:ident $unsuccessful:ident) => {
        #[doc = concat!(
            $protocol_name, ", as the types that its deviations are answered with: the \
             answer to a [`Deviation`] has the `TypeOfError`, the `CauseProtocol`, the \
             `CriticalityDiagnostics-IE-Item` and the `CriticalityDiagnostics` of the \
             protocol. The traits of `oxirush_aper::protocol` name the protocol by it."
        )]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $protocol;

        #[doc = concat!(
            "One way in which a PDU is not as the specification has a sender construct it: \
             what `check()` of a PDU reports, in the types of ", $protocol_name, ". See \
             [`oxirush_aper::check::Deviation`], which the protocols share, for its variants \
             and what each says."
        )]
        pub type Deviation = $crate::check::Deviation<$protocol>;

        impl $protocol {
            /// The object set of each message of the protocol: its direction, its procedure
            /// code, its name, the criticality of its procedure and its IEs, each with its
            /// criticality and its presence.
            pub fn object_sets() -> &'static [$crate::ObjectSet] {
                crate::registry::OBJECT_SETS
            }

            /// The object set of the message of a direction and a procedure code; `None`
            /// where the specification has no such message.
            pub fn object_set(
                direction: $crate::Direction,
                procedure_code: u8,
            ) -> Option<&'static $crate::ObjectSet> {
                $crate::protocol::object_set::<$protocol>(direction, procedure_code)
            }

            /// The object set of the message of a name: its letters and its digits,
            /// whatever their case and whatever is between them.
            pub fn object_set_named(name: &str) -> Option<&'static $crate::ObjectSet> {
                $crate::protocol::object_set_named::<$protocol>(name)
            }

            /// The identifier of each IE with the name that ASN.1 gives it after `id-`, in
            /// the order of the identifiers.
            pub fn ie_names() -> &'static [(u16, &'static str)] {
                crate::registry::IE_NAMES
            }

            /// The criticality that ASN.1 assigns to the IE `id` where a value holds it
            /// alone, in a single container: an item of a list of single containers, or
            /// the alternative that extends a CHOICE. `None` for an IE that no object set
            /// of a single container has, as the IEs of a message, and for one that two of
            /// these sets give two criticalities.
            pub fn item_criticality(id: u16) -> Option<$crate::Criticality> {
                let mut items = crate::registry::ITEM_CRITICALITIES.iter();
                items.find(|(known, _)| *known == id).map(|(_, criticality)| *criticality)
            }
        }

        impl $crate::protocol::Protocol for $protocol {
            const NAME: &'static str = $protocol_name;
            type Pdu<'a> = crate::$bindings::$pdu<'a>;
            type Field<'a> = crate::$bindings::ProtocolIEField<'a>;
            const __OBJECT_SETS: &'static [$crate::protocol::ObjectSet] =
                crate::registry::OBJECT_SETS;
            const __OBJECT_SET_INDEX: &'static [[u16; 256]; 3] = &crate::registry::OBJECT_SET_INDEX;
            const __IE_NAMES: &'static [(u16, &'static str)] = crate::registry::IE_NAMES;
            const __KEY_IES: &'static [u16] = crate::registry::KEY_IES;
            #[inline]
            fn __decodes<'a>(
                id: u16,
                octets: &'a [u8],
                lists: &'a mut $crate::protocol::__Lists,
            ) -> Option<Result<(Option<$crate::Error>, $crate::Faults), $crate::Error>> {
                crate::registry::decodes(id, octets, lists)
            }
        }

        impl $crate::check::Diagnostics for $protocol {
            type TypeOfError = crate::$bindings::TypeOfError;
            type Cause = crate::$bindings::CauseProtocol;
            type Item = crate::$bindings::CriticalityDiagnosticsIEItem;
            type CriticalityDiagnostics = crate::$bindings::CriticalityDiagnostics;

            fn name(id: u16) -> Option<&'static str> {
                $crate::protocol::name::<$protocol>(id)
            }

            fn type_of_error(missing: bool) -> crate::$bindings::TypeOfError {
                match missing {
                    true => crate::$bindings::TypeOfError::missing,
                    false => crate::$bindings::TypeOfError::not_understood,
                }
            }

            fn cause(cause: $crate::check::ProtocolCause) -> crate::$bindings::CauseProtocol {
                use crate::$bindings::CauseProtocol;
                use $crate::check::ProtocolCause;
                match cause {
                    ProtocolCause::TransferSyntaxError => CauseProtocol::transfer_syntax_error,
                    ProtocolCause::AbstractSyntaxErrorReject => {
                        CauseProtocol::abstract_syntax_error_reject
                    }
                    ProtocolCause::AbstractSyntaxErrorIgnoreAndNotify => {
                        CauseProtocol::abstract_syntax_error_ignore_and_notify
                    }
                    ProtocolCause::AbstractSyntaxErrorFalselyConstructedMessage => {
                        CauseProtocol::abstract_syntax_error_falsely_constructed_message
                    }
                    // A cause that a later version of oxirush-aper gives.
                    _ => CauseProtocol::unspecified,
                }
            }

            fn item(
                criticality: $crate::Criticality,
                id: u16,
                type_of_error: crate::$bindings::TypeOfError,
            ) -> crate::$bindings::CriticalityDiagnosticsIEItem {
                crate::$bindings::CriticalityDiagnosticsIEItem {
                    ie_criticality: criticality,
                    ie_id: crate::$bindings::ProtocolIEID(id),
                    type_of_error,
                    ie_extensions: None,
                }
            }

            fn criticality_diagnostics(
                triggering: Option<(u8, $crate::Direction)>,
                criticality: $crate::Criticality,
                items: Option<Vec<crate::$bindings::CriticalityDiagnosticsIEItem>>,
            ) -> crate::$bindings::CriticalityDiagnostics {
                use crate::$bindings::{
                    CriticalityDiagnosticsIEList, ProcedureCode, TriggeringMessage,
                };
                let message = |direction| match direction {
                    $crate::Direction::Initiating => TriggeringMessage::$initiating,
                    $crate::Direction::Successful => TriggeringMessage::$successful,
                    $crate::Direction::Unsuccessful => TriggeringMessage::$unsuccessful,
                };
                crate::$bindings::CriticalityDiagnostics {
                    procedure_code: triggering.map(|(code, _)| ProcedureCode(code)),
                    triggering_message: triggering.map(|(_, direction)| message(direction)),
                    procedure_criticality: Some(criticality),
                    ies_criticality_diagnostics: items.map(CriticalityDiagnosticsIEList),
                    ie_extensions: None,
                }
            }
        }

        impl $crate::protocol::InProtocol for crate::$bindings::ProtocolIEField<'_> {
            type Protocol = $protocol;
        }

        impl<'a> $crate::protocol::Field<'a> for crate::$bindings::ProtocolIEField<'a> {
            #[inline]
            fn id(&self) -> u16 {
                self.id.0
            }
            #[inline]
            fn criticality(&self) -> $crate::Criticality {
                self.criticality
            }
            #[inline]
            fn value(&self) -> &$crate::Octets<'a> {
                &self.value
            }
            #[inline]
            fn __new(
                id: u16,
                criticality: $crate::Criticality,
                value: $crate::Octets<'a>,
            ) -> Self {
                Self {
                    id: crate::$bindings::ProtocolIEID(id),
                    criticality,
                    value,
                }
            }
        }

        impl $crate::protocol::InProtocol for crate::$bindings::$pdu<'_> {
            type Protocol = $protocol;
        }

        impl<'a> $crate::protocol::Pdu<'a> for crate::$bindings::$pdu<'a> {
            #[inline]
            fn direction(&self) -> $crate::Direction {
                Self::direction(self)
            }
            #[inline]
            fn procedure_code(&self) -> u8 {
                Self::procedure_code(self)
            }
            #[inline]
            fn criticality(&self) -> $crate::Criticality {
                match self {
                    Self::initiatingMessage(message) => message.criticality,
                    Self::successfulOutcome(message) => message.criticality,
                    Self::unsuccessfulOutcome(message) => message.criticality,
                }
            }
            #[inline]
            fn value(&self) -> &$crate::Octets<'a> {
                match self {
                    Self::initiatingMessage(message) => &message.value,
                    Self::successfulOutcome(message) => &message.value,
                    Self::unsuccessfulOutcome(message) => &message.value,
                }
            }
            fn __set_value(&mut self, value: $crate::Octets<'a>) {
                match self {
                    Self::initiatingMessage(message) => message.value = value,
                    Self::successfulOutcome(message) => message.value = value,
                    Self::unsuccessfulOutcome(message) => message.value = value,
                }
            }
            fn __of(
                direction: $crate::Direction,
                procedure_code: u8,
                criticality: $crate::Criticality,
                value: $crate::Octets<'a>,
            ) -> Self {
                use crate::$bindings::{
                    InitiatingMessage, ProcedureCode, SuccessfulOutcome, UnsuccessfulOutcome,
                };
                let procedure_code = ProcedureCode(procedure_code);
                match direction {
                    $crate::Direction::Initiating => Self::initiatingMessage(InitiatingMessage {
                        procedure_code,
                        criticality,
                        value,
                    }),
                    $crate::Direction::Successful => Self::successfulOutcome(SuccessfulOutcome {
                        procedure_code,
                        criticality,
                        value,
                    }),
                    $crate::Direction::Unsuccessful => {
                        Self::unsuccessfulOutcome(UnsuccessfulOutcome {
                            procedure_code,
                            criticality,
                            value,
                        })
                    }
                }
            }
        }

        // A PDU is what the macro that extracts IEs reads them from, as the message that
        // it holds.
        impl<'p, 'a, M: $crate::protocol::Message<'a, Protocol = $protocol>>
            $crate::protocol::__Holds<M> for crate::$bindings::$pdu<'p>
        {
            #[inline]
            fn __message(&self) -> Result<&'static str, $crate::Error> {
                $crate::protocol::__pdu_holds::<Self, M>(self)
            }
        }

        impl<'s, 'p: 's> $crate::protocol::__Source<'s> for crate::$bindings::$pdu<'p> {
            type Protocol = $protocol;

            #[inline]
            fn __source<N>(
                &'s self,
            ) -> Result<$crate::protocol::Source<'s, $protocol>, $crate::Error>
            where
                Self: $crate::protocol::__Holds<N>,
            {
                let message = <Self as $crate::protocol::__Holds<N>>::__message(self)?;
                let octets = <Self as $crate::protocol::Pdu<'p>>::value(self);
                Ok($crate::protocol::Source::__of_octets(message, octets.as_slice()))
            }
        }
    };
}

/// `extract_ngap_ies!` and `extract_s1ap_ies!`: the IEs that the fields ask for, from a
/// message, a transfer or a PDU, in one pass over its IEs, each decoded once.
#[doc(hidden)]
#[macro_export]
macro_rules! __extract_ies {
    ($k:tt, $bindings:ident, $msg_var:expr, $msg:ident,
        $($kind:ident $name:ident : $ty:ty = $ie_name:ident ($bind:ident) $(=> $expr:expr)?),+
        $(,)?
    ) => {
        // The name is the type of what the IEs are read from, which has protocol IEs.
        $crate::protocol::__message_of_protocol_ies::<$k::$bindings::$msg<'_>>();
        // The object set of the message has each IE.
        $(
            const {
                $crate::protocol::__assigned::<$k::$bindings::$msg<'static>>(
                    <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                    concat!(
                        stringify!($msg),
                        " has no IE ",
                        stringify!($ie_name),
                        ": to read it all the same, call `ie::<ie::",
                        stringify!($ie_name),
                        ">()`"
                    ),
                );
            }
        )+
        // The first occurrence of each IE, in one pass over the container, which decodes
        // none.
        $(
            #[allow(unused_mut)]
            let mut $name = ::core::option::Option::None;
        )+
        #[allow(unused_mut)]
        let mut _failed: ::core::option::Option<$crate::Error> = ::core::option::Option::None;
        {
            #[allow(unused_imports)]
            use $crate::protocol::__Source as _;
            match (&$msg_var).__source::<$k::$bindings::$msg<'_>>() {
                ::core::result::Result::Err(_error) => _failed = ::core::option::Option::Some(_error),
                ::core::result::Result::Ok(_source) => {
                    let _read = _source.__each(|_entry| {
                        $(
                            if _entry.id() == <$k::ie::$ie_name as $crate::protocol::Ie>::ID
                                && $name.is_none()
                            {
                                $name = ::core::option::Option::Some(_entry.clone());
                            }
                        )+
                    });
                    if let ::core::result::Result::Err(_error) = _read {
                        // The IEs cannot be read: no field has an IE.
                        $( $name = ::core::option::Option::None; )+
                        _failed = ::core::option::Option::Some(_error);
                    }
                }
            }
        }
        // The IEs that could not be read are the error of the first `req` or `opt` field.
        $( $crate::__extract_ie!(@failed $kind _failed); )+
        // Each field, of the IE that was found, decoded, in the order of the fields: the
        // first `req` or `opt` field that has no value returns why.
        $(
            $crate::__extract_ie!(@take $kind $name: $ty = $ie_name($bind) $(=> $expr)?,
                $k, $bindings, $msg);
        )+
    };
}

/// The arms of the macro that extracts IEs that its expansion calls: the value of a field,
/// the error of the IEs that could not be read, and what a field is after the pass.
#[doc(hidden)]
#[macro_export]
macro_rules! __extract_ie {
    // The value of the IE, or the one value that its type is a name for: what the type of
    // the field says.
    (@val $bind:ident) => {
        ::core::convert::Into::into($bind)
    };
    (@val $_bind:ident, $expr:expr) => {
        $expr
    };
    // The IEs could not be read: a `req` or an `opt` field returns why, and a `lax` field
    // is `None`.
    (@failed req $failed:ident) => {
        if let ::core::option::Option::Some(_error) = $failed.take() {
            return ::core::result::Result::Err(::core::convert::From::from(_error));
        }
    };
    (@failed opt $failed:ident) => {
        if let ::core::option::Option::Some(_error) = $failed.take() {
            return ::core::result::Result::Err(::core::convert::From::from(_error));
        }
    };
    (@failed $kind:ident $failed:ident) => {};
    // `$bind` is out of scope where `$name` is assigned, as both may have the same name.
    (@take req $name:ident: $ty:ty = $ie_name:ident($bind:ident) $(=> $expr:expr)?,
        $k:tt, $bindings:ident, $msg:ident) => {
        let $name: $ty = match &$name {
            ::core::option::Option::Some(_entry) => match _entry.decode::<$k::ie::$ie_name>(
                <$k::$bindings::$msg<'_> as $crate::AsnType>::NAME,
            ) {
                ::core::result::Result::Ok($bind) => $crate::__extract_ie!(@val $bind $(, $expr)?),
                // The error of the enclosing function, converted as `?` converts one.
                ::core::result::Result::Err(_error) => {
                    return ::core::result::Result::Err(::core::convert::From::from(_error));
                }
            },
            ::core::option::Option::None => {
                return ::core::result::Result::Err(::core::convert::From::from(
                    $crate::protocol::__missing_ie::<$k::$bindings::$msg<'_>>(
                        <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                        stringify!($name),
                    ),
                ));
            }
        };
    };
    (@take opt $name:ident: $ty:ty = $ie_name:ident($bind:ident) $(=> $expr:expr)?,
        $k:tt, $bindings:ident, $msg:ident) => {
        let $name: ::core::option::Option<$ty> = match &$name {
            ::core::option::Option::Some(_entry) => match _entry.decode::<$k::ie::$ie_name>(
                <$k::$bindings::$msg<'_> as $crate::AsnType>::NAME,
            ) {
                ::core::result::Result::Ok($bind) => {
                    ::core::option::Option::Some($crate::__extract_ie!(@val $bind $(, $expr)?))
                }
                ::core::result::Result::Err(_error) => {
                    return ::core::result::Result::Err(::core::convert::From::from(_error));
                }
            },
            ::core::option::Option::None => ::core::option::Option::None,
        };
    };
    // The IE if it decodes: nothing is returned.
    (@take lax $name:ident: $ty:ty = $ie_name:ident($bind:ident) $(=> $expr:expr)?,
        $k:tt, $bindings:ident, $msg:ident) => {
        let $name: ::core::option::Option<$ty> = match &$name {
            ::core::option::Option::Some(_entry) => match _entry.decode::<$k::ie::$ie_name>(
                <$k::$bindings::$msg<'_> as $crate::AsnType>::NAME,
            ) {
                ::core::result::Result::Ok($bind) => {
                    ::core::option::Option::Some($crate::__extract_ie!(@val $bind $(, $expr)?))
                }
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            },
            ::core::option::Option::None => ::core::option::Option::None,
        };
    };
    (@take $kind:ident $name:ident: $ty:ty = $ie_name:ident($bind:ident) $(=> $expr:expr)?,
        $k:tt, $bindings:ident, $msg:ident) => {
        compile_error!(concat!(
            "`",
            stringify!($kind),
            "` is no kind of field: write req, opt or lax before the name of the field ",
            stringify!($name),
        ));
    };
}

/// `build_ngap!` and `build_s1ap!`: the PDU of a message and its IEs, with the
/// criticality of the procedure of the message or the one written before it.
#[doc(hidden)]
#[macro_export]
macro_rules! __build {
    ($k:tt, $bindings:ident, $name:literal, REJECT $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $crate::Criticality::Reject, $msg, $($($ies)*)?)
    };
    ($k:tt, $bindings:ident, $name:literal, IGNORE $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $crate::Criticality::Ignore, $msg, $($($ies)*)?)
    };
    ($k:tt, $bindings:ident, $name:literal, NOTIFY $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $crate::Criticality::Notify, $msg, $($($ies)*)?)
    };
    // The criticality of the PDU is that of its procedure.
    ($k:tt, $bindings:ident, $name:literal, $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings,
            <$k::$bindings::$msg<'static> as $crate::protocol::Message<'static>>::CRITICALITY,
            $msg, $($($ies)*)?)
    };
    // What is not written so, which says what is wrong.
    ($k:tt, $bindings:ident, $name:literal, $($other:tt)*) => {
        compile_error!(concat!(
            $name,
            " takes the message, after REJECT, IGNORE or NOTIFY for a PDU of another \
             criticality than its procedure, then each IE as `Name(value)`, \
             `OPT Name(option)` or `CRITICALITY Name(value)`"
        ))
    };
}

/// What the macro that builds a PDU does once the criticality of the PDU is an expression.
#[doc(hidden)]
#[macro_export]
macro_rules! __build_pdu {
    ($k:tt, $bindings:ident, $outer:expr, $msg:ident, $($ies:tt)*) => {{
        // The message is a container of protocol IEs.
        $crate::protocol::__message_of_protocol_ies::<$k::$bindings::$msg<'static>>();
        #[allow(unused_mut)]
        let mut _message = $crate::protocol::__Message::<
            <$k::$bindings::$msg<'static> as $crate::protocol::InProtocol>::Protocol,
        >::new();
        $crate::__build_ies!($k, $bindings, _message, $msg, $($ies)*);
        _message.pdu::<$k::$bindings::$msg<'static>>($outer)
    }};
}

/// The IEs of a call of the macro that builds a PDU, one after the other, into the message
/// that is written: each with its criticality, or with the one that the object set assigns
/// it. `OPT` stands before an IE whose value is an `Option`.
#[doc(hidden)]
#[macro_export]
macro_rules! __build_ies {
    ($k:tt, $bindings:ident, $message:ident, $msg:ident $(,)?) => {};
    ($k:tt, $bindings:ident, $message:ident, $msg:ident,
        REJECT $ie_name:ident ($($ie_value:tt)+) $(, $($rest:tt)*)?) => {
        $message.ie(
            <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
            $crate::Criticality::Reject,
            &<$k::ie::$ie_name as $crate::protocol::Ie>::value(($($ie_value)+)),
        );
        $crate::__build_ies!($k, $bindings, $message, $msg, $($($rest)*)?);
    };
    ($k:tt, $bindings:ident, $message:ident, $msg:ident,
        IGNORE $ie_name:ident ($($ie_value:tt)+) $(, $($rest:tt)*)?) => {
        $message.ie(
            <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
            $crate::Criticality::Ignore,
            &<$k::ie::$ie_name as $crate::protocol::Ie>::value(($($ie_value)+)),
        );
        $crate::__build_ies!($k, $bindings, $message, $msg, $($($rest)*)?);
    };
    ($k:tt, $bindings:ident, $message:ident, $msg:ident,
        NOTIFY $ie_name:ident ($($ie_value:tt)+) $(, $($rest:tt)*)?) => {
        $message.ie(
            <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
            $crate::Criticality::Notify,
            &<$k::ie::$ie_name as $crate::protocol::Ie>::value(($($ie_value)+)),
        );
        $crate::__build_ies!($k, $bindings, $message, $msg, $($($rest)*)?);
    };
    ($k:tt, $bindings:ident, $message:ident, $msg:ident,
        OPT $ie_name:ident ($($ie_value:tt)+) $(, $($rest:tt)*)?) => {
        if let Some(value) = ($($ie_value)+) {
            $message.ie(
                <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                $crate::__assigned_criticality!($k, $bindings, $msg, $ie_name),
                &<$k::ie::$ie_name as $crate::protocol::Ie>::value(value),
            );
        }
        $crate::__build_ies!($k, $bindings, $message, $msg, $($($rest)*)?);
    };
    ($k:tt, $bindings:ident, $message:ident, $msg:ident,
        $ie_name:ident ($($ie_value:tt)+) $(, $($rest:tt)*)?) => {
        $message.ie(
            <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
            $crate::__assigned_criticality!($k, $bindings, $msg, $ie_name),
            &<$k::ie::$ie_name as $crate::protocol::Ie>::value(($($ie_value)+)),
        );
        $crate::__build_ies!($k, $bindings, $message, $msg, $($($rest)*)?);
    };
    ($k:tt, $bindings:ident, $message:ident, $msg:ident, $($other:tt)*) => {
        $crate::__ie_syntax!($($other)*)
    };
}

/// The criticality that the object set of a message assigns to an IE, as a constant. An IE
/// that the set does not have does not compile.
#[doc(hidden)]
#[macro_export]
macro_rules! __assigned_criticality {
    ($k:tt, $bindings:ident, $msg:ident, $ie_name:ident) => {
        const {
            $crate::protocol::__assigned::<$k::$bindings::$msg<'static>>(
                <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                concat!(
                    stringify!($msg),
                    " has no IE ",
                    stringify!($ie_name),
                    ": to send it all the same, write its criticality, as `IGNORE ",
                    stringify!($ie_name),
                    "(..)`"
                ),
            )
        }
    };
}

/// Why the IEs of a call of the macro that builds a PDU are not written as they are read:
/// the one that is not, by its name.
#[doc(hidden)]
#[macro_export]
macro_rules! __ie_syntax {
    // An IE that is written so: the fault is in one that follows.
    ($criticality:ident $name:ident ($($value:tt)*) $(, $($rest:tt)*)?) => {
        $crate::__ie_syntax!($($($rest)*)?)
    };
    ($name:ident ($($value:tt)*) $(, $($rest:tt)*)?) => {
        $crate::__ie_syntax!($($($rest)*)?)
    };
    ($($other:tt)*) => {
        compile_error!(
            "each IE is written `CRITICALITY Name(value)`, with REJECT, IGNORE or NOTIFY \
             as its criticality, `Name(value)` for the one that its message assigns it, or \
             `OPT Name(option)` for an IE that is written when the option has a value, and \
             a comma after it"
        )
    };
}

/// The criticality of a line of the registry of a protocol, as ASN.1 names it.
#[doc(hidden)]
#[macro_export]
macro_rules! __criticality {
    (reject) => {
        $crate::Criticality::Reject
    };
    (ignore) => {
        $crate::Criticality::Ignore
    };
    (notify) => {
        $crate::Criticality::Notify
    };
}
