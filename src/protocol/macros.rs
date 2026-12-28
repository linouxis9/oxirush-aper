//! The macros behind the protocol crates.
//!
//! The registry of a protocol crate calls some to write its types. The public macros of
//! the crate, such as `build_ngap!`, call the others. They are hidden from the
//! documentation.

/// Takes the procedures of a protocol, from its `src/registry.rs`.
///
/// A procedure has its code, its name and its criticality. Each of its messages has its
/// direction, its kind, its name in ASN.1 and its object set: the identifier, the
/// criticality and the presence of each IE. A private message has no object set.
///
/// It writes the kinds of a PDU, the traits of each message, and the tables of the
/// messages.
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
        /// The message of a PDU: `kind()` of the PDU returns it.
        #[derive(Clone, Debug, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum $kind {
            $($(#[doc = concat!("`", $initiating_name, "`.")] $initiating,)?)*
            $($(#[doc = concat!("`", $successful_name, "`.")] $successful,)?)*
            $($(#[doc = concat!("`", $unsuccessful_name, "`.")] $unsuccessful,)?)*
            /// A procedure that the specification does not have in this direction.
            Other { direction: $crate::Direction, procedure_code: u8 },
        }

        impl $kind {
            /// Returns the procedure code.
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

            /// Returns the message that this one answers.
            ///
            /// Returns `None` for an initiating message and for an unknown procedure.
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
            /// Returns which message this PDU has.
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

        // The object set of each message.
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

        // The index in `OBJECT_SETS`, by direction and procedure code.
        pub(crate) const OBJECT_SET_INDEX: [[u16; 256]; 3] =
            $crate::protocol::__object_set_index(OBJECT_SETS);

        // The object set of each message, the functions of its type and the path of its
        // type.
        #[cfg(feature = "tree")]
        pub(crate) const MESSAGES: &[$crate::paths::Message] = &[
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

/// Implements the traits of a message. Without a list of IEs, it is a private message.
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
            $crate::__message!(@built $protocol);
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
            $crate::__message!(@built $protocol);
        }
        $crate::__readers!($protocol, "message", $type);
    };
    (@built $protocol:path) => {
        type __Built = <$protocol as $crate::protocol::Protocol>::Pdu<'static>;
        #[inline]
        fn __built(octets: $crate::Octets<'static>) -> Self::__Built {
            use $crate::protocol::Message;
            $crate::protocol::__pdu_of::<Self>(Self::CRITICALITY, octets)
        }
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

/// Writes `ies`, `ie`, `opt_ie`, `items`, `set_ie` and `put_ie` of a message or a transfer.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __readers {
    ($protocol:path, $what:literal, $type:ty) => {
        impl<'a> $type {
            #[doc = concat!(
                "Returns an iterator over every occurrence of the IE `T` in this ", $what, ".\n\n\
                 No other IE is decoded.\n\n\
                 # Errors\n\n\
                 `UndecodableIe`: a value does not decode. The iterator continues with the next \
                 one."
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
                "Decodes the first IE `T` of this ", $what, ".\n\n\
                 No other IE is decoded. Use [`opt_ie`](Self::opt_ie) for an IE that can be \
                 absent, and [`ies`](Self::ies) for the repeated ones.\n\n\
                 # Errors\n\n\
                 - `MissingIe`: the ", $what, " does not have the IE.\n\
                 - `UndecodableIe`: the value does not decode."
            )]
            #[inline]
            pub fn ie<T: $crate::protocol::Ie<Protocol = $protocol>>(
                &self,
            ) -> Result<T::Value<'_>, $crate::Error> {
                self.opt_ie::<T>()?
                    .ok_or_else(|| $crate::protocol::__missing_ie::<Self>(T::ID))
            }

            #[doc = concat!(
                "Decodes the first IE `T` of this ", $what, ", or returns `None` if it does \
                 not have the IE.\n\n\
                 No other IE is decoded.\n\n\
                 # Errors\n\n\
                 `UndecodableIe`: the value does not decode."
            )]
            #[inline]
            pub fn opt_ie<T: $crate::protocol::Ie<Protocol = $protocol>>(
                &self,
            ) -> Result<Option<T::Value<'_>>, $crate::Error> {
                self.ies::<T>().next().transpose()
            }

            #[doc = concat!(
                "Returns an iterator over the items of the first list `L` in this ", $what, ".\n\n\
                 The items are decoded one by one, and the list is not allocated. The iterator \
                 is empty if there is no such list.\n\n\
                 An item of another IE is skipped, unless its criticality is `reject`. \
                 `oxirush_aper::protocol::Items` lists the errors."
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
                "Changes the value of the first IE `T` in this ", $what, ", and returns `true`. \
                 Returns `false` if it does not have the IE.\n\n\
                 [`put_ie`](Self::put_ie) also adds the IE.\n\n\
                 # Errors\n\n\
                 `Encode`: the value does not encode."
            )]
            pub fn set_ie<'v, T: $crate::protocol::Ie<Protocol = $protocol>>(
                &mut self,
                value: impl Into<T::Value<'v>>,
            ) -> Result<bool, $crate::Error> {
                $crate::protocol::__set_ie::<T, _>(&mut self.protocol_ies.0, &value.into())
            }

            #[doc = concat!(
                "Changes the value of the IE `T` in this ", $what, ", or adds the IE.\n\n\
                 An IE that the ", $what, " has keeps its criticality and its position. A new IE \
                 gets the criticality and the position of the specification.\n\n\
                 # Errors\n\n\
                 - `Argument`: the ", $what, " cannot have this IE, and does not have it.\n\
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

/// Takes the transfers of a protocol, from its `src/registry.rs`: the name of each in
/// ASN.1, its type and its object set.
///
/// It implements the traits of each transfer, and writes its methods.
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
                type __Built = $crate::Containing<'static, crate::$bindings::$type<'static>>;
                #[inline]
                fn __built(octets: $crate::Octets<'static>) -> Self::__Built {
                    octets.into()
                }
            }
            impl<'a> $crate::protocol::Transfer<'a> for crate::$bindings::$type<'a> {}
            $crate::__readers!(crate::$protocol, "transfer", crate::$bindings::$type<'a>);
            impl crate::$bindings::$type<'_> {
                #[doc = concat!(
                    "Compares the octets of a ", $name, " with its specification, and returns \
                     the deviations.\n\n\
                     It covers the presence, the order, the criticality and the value of each \
                     IE.\n\n\
                     # Errors\n\n\
                     `Decode`: the list of IEs cannot be read, for example because the octets \
                     end too early."
                )]
                pub fn check(
                    octets: &[u8],
                ) -> Result<Vec<$crate::check::Deviation<crate::$protocol>>, $crate::Error> {
                    $crate::protocol::check_transfer::<Self>(octets)
                }

                #[doc = concat!(
                    "Compares the octets of a ", $name, " with its specification, but does \
                     not decode the values of the IEs.\n\n\
                     # Errors\n\n\
                     `Decode`: the list of IEs cannot be read, for example because the octets \
                     end too early."
                )]
                pub fn check_structure(
                    octets: &[u8],
                ) -> Result<Vec<$crate::check::Deviation<crate::$protocol>>, $crate::Error> {
                    $crate::protocol::check_transfer_structure::<Self>(octets)
                }
            }
        )*

        // The name of each transfer in ASN.1, the name of its type, and its object set.
        #[cfg(feature = "tree")]
        pub(crate) const TRANSFERS: &[$crate::paths::Transfer] = &[$((
            $name,
            stringify!($type),
            <crate::$bindings::$type<'static> as $crate::protocol::Container<'static>>::__IES,
        ),)*];
    };
}

/// Takes the IEs that can extend each type, from the `src/registry.rs` of a protocol: the
/// name of the type in ASN.1, the type and its extension set.
///
/// The decoder of a type names its set `crate::registry::extensions::TYPE`.
#[doc(hidden)]
#[macro_export]
macro_rules! __extension_sets {
    ($($name:literal $type:ident [$($ie:literal $criticality:ident $presence:ident),*];)*) => {
        #[allow(non_upper_case_globals)]
        pub(crate) mod extensions {
            $(pub(crate) static $type: $crate::protocol::__ExtensionSet =
                $crate::protocol::__ExtensionSet::new($name, &[$((
                    $ie,
                    $crate::__criticality!($criticality),
                    $crate::__presence!($presence),
                )),*]);)*
        }

        // The extension sets by the name of the type.
        #[cfg(feature = "tree")]
        pub(crate) const EXTENSION_SETS: $crate::paths::ExtensionSets =
            &[$((stringify!($type), &extensions::$type)),*];
    };
}

/// Writes an object set, or `None` for a private message.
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

/// Converts a presence of the registry.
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

/// Returns the object set of a message, as a constant.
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

/// Writes the marker type of an IE, if it has a name: the protocol, the identifier and the
/// name of the IE, the type of the value, then the type that its octets contain.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __ie {
    ($protocol:ident $id:literal $name:literal, $ie:ty $(, $contents:ty)?) => {};
    ($protocol:ident $id:literal $name:literal, $ie:ty, $contents:ty => $own:ident) => {
        $crate::__ie!($protocol $id $name, $crate::Containing<'a, $contents> => $own);
    };
    ($protocol:ident $id:literal $name:literal, $ie:ty => $own:ident) => {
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
    };
}

/// Takes the IEs of a protocol, from its `src/registry.rs`. A line has, in this order:
///
/// - the identifier
/// - the criticality, for an IE that is alone in a container
/// - the name in ASN.1
/// - `@ key`, if the IE has a key
/// - the type of the value, then the type that its octets contain
/// - the name that the macros take
/// - after `where`, the type of the IE for each type that it extends
///
/// It writes the marker type of each IE, and the tables of the IEs.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __ies {
    (protocol $protocol:ident $protocol_name:literal, bindings $bindings:ident;
    $($id:literal $($item:ident)? $name:literal $(@ $key:ident)?
        $($ie:ty $(, $contents:ty)? $(=> $own:ident)?)?
        $(where [$($extending:ty: $($extended:ident)+),+])?;
    )*) => {
        // The protocol crate has the page of the module, where it names it.
        #[allow(non_camel_case_types)]
        pub mod ie {
            $($(
                $crate::__ie!($protocol $id $name, $ie $(, $contents)? $(=> $own)?);
            )?)*
        }

        // The identifier and the name of each IE, sorted by identifier.
        pub(crate) const IE_NAMES: &[(u16, &str)] = &[$(($id, $name),)*];

        // See `Protocol::__decodes`.
        #[allow(clippy::type_complexity)]
        pub(crate) fn decodes<'a>(
            id: u16,
            extended: Option<&str>,
            octets: &'a [u8],
            lists: &'a mut $crate::protocol::__Lists,
        ) -> Option<Result<(Option<$crate::Error>, $crate::Faults), $crate::Error>> {
            match (id, extended) {
                $($(
                    ($id, _) => Some($crate::protocol::__deviating::<$ie>(octets, lists)),
                )?)*
                $($($($(
                    ($id, Some(owner)) if owner == <crate::$bindings::$extended as $crate::AsnType>::NAME => {
                        Some($crate::protocol::__deviating::<$extending>(octets, lists))
                    }
                )+)+)?)*
                _ => None,
            }
        }

        // IE types that can contain a key.
        pub(crate) const KEY_IES: &[u16] = &[$($({ let _ = stringify!($key); $id },)?)*];

        // The criticality of each IE that is alone in a container.
        pub(crate) const ITEM_CRITICALITIES: &[(u16, $crate::Criticality)] =
            &[$($(($id, $crate::__criticality!($item)),)?)*];

        // The type of each IE, and the type that its octets contain.
        #[cfg(feature = "tree")]
        pub(crate) const IE_TYPES: &[(u16, &str, &str)] = &[
            $($(($id, stringify!($ie), concat!($(stringify!($contents))?)),)?)*
        ];

        // The IEs whose type depends on the type that they extend: the identifier, the
        // extended type and the type of the IE there.
        #[cfg(feature = "tree")]
        pub(crate) const EXTENSION_TYPES: &[(u16, &str, &str)] = &[
            $($($($(($id, stringify!($extended), stringify!($extending)),)+)+)?)*
        ];

        // The type of the IE `id` where it extends the type `extended`, if it depends on
        // it.
        #[cfg(feature = "tree")]
        #[allow(clippy::match_single_binding)]
        pub(crate) fn extension(id: u16, extended: &str) -> Option<$crate::paths::Typed> {
            match (id, extended) {
                $($($($(($id, stringify!($extended)) => {
                    Some($crate::__typed!($extending))
                })+)+)?)*
                _ => None,
            }
        }

        #[cfg(feature = "tree")]
        pub(crate) fn ie(id: u16) -> Result<$crate::paths::Typed, $crate::paths::Error> {
            match id {
                $($($id => Ok($crate::__typed!($ie)),)?)*
                _ => {
                    // An IE that has a type for each type that it extends has none
                    // elsewhere.
                    let extensions = EXTENSION_TYPES.iter().filter(|(known, ..)| *known == id);
                    let extended: Vec<_> = extensions.map(|(_, extended, _)| *extended).collect();
                    let reason = match extended.is_empty() {
                        true => format!("{} IE {id} is unknown", $protocol_name),
                        false => format!(
                            "{} IE {id} has a type where it extends {}, and none here",
                            $protocol_name,
                            extended.join(", ")
                        ),
                    };
                    Err($crate::paths::Error::new($crate::paths::ErrorKind::OctetsOnly, "", reason))
                }
            }
        }

        #[cfg(feature = "tree")]
        #[allow(clippy::match_single_binding)]
        pub(crate) fn ie_contents(id: u16) -> Option<$crate::paths::Typed> {
            match id {
                $($($($id => Some($crate::__typed!($contents)),)?)?)*
                _ => None,
            }
        }
    };
}

/// Takes the lists of a protocol whose items are IEs, from its `src/registry.rs`.
///
/// A line has the type of the list, then the marker type, the type and the criticality
/// of the item. The minimum and the maximum size follow, then the marker types of the
/// IEs that have this list as their value.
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
                    "Creates the list from its items.\n\n\
                     Each item becomes the IE [`", stringify!($item), "`](crate::ie::",
                    stringify!($item), ") with the criticality `", stringify!($criticality),
                    "`, as in the specification.\n\n\
                     # Errors\n\n\
                     `Encode`: an item does not encode."
                )]
                pub fn from_items(
                    items: impl IntoIterator<Item = $value>,
                ) -> Result<Self, $crate::Error> {
                    $crate::protocol::__items_of::<Self, crate::registry::ie::$item>(items)
                        .map(Self)
                }

                #[doc = concat!(
                    "Returns an iterator over the items, which are the IE [`",
                    stringify!($item), "`](crate::ie::", stringify!($item), ").\n\n\
                     An item of another IE is skipped, unless its criticality is `reject`. \
                     `oxirush_aper::protocol::Items` lists the errors."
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

        // The object set of the items of each list, by the name of its type.
        #[cfg(feature = "tree")]
        pub(crate) const LISTS: &[(&str, &$crate::protocol::__ItemSet)] = &[$($((
            stringify!($list),
            <crate::$bindings::$list<'static> as $crate::protocol::__ListOfIes>::__ITEMS,
        ),)*)?];
    };
}

/// Writes the marker type of a protocol and its traits.
///
/// `triggering` has the names of the `TriggeringMessage` values, in the order of the
/// directions.
#[doc(hidden)]
#[macro_export]
// The registry of a protocol calls it in its crate, whose items `crate::` names.
#[allow(clippy::crate_in_macro_def)]
macro_rules! __protocol {
    (protocol $protocol:ident $protocol_name:literal, bindings $bindings:ident, pdu $pdu:ident,
        triggering $initiating:ident $successful:ident $unsuccessful:ident) => {
        #[doc = concat!(
            "The marker type of ", $protocol_name, ".\n\n\
             Its functions return the messages of the specification, with the IEs that each can \
             have. The traits of [`oxirush_aper::protocol`] take it as their protocol."
        )]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $protocol;

        #[doc = concat!(
            "The types are those of ", $protocol_name, ". \
             [`oxirush_aper::check::Deviation`] lists the variants."
        )]
        pub type Deviation = $crate::check::Deviation<$protocol>;

        impl $protocol {
            /// Returns every message, with the IEs that it can have.
            pub fn object_sets() -> &'static [$crate::ObjectSet] {
                crate::registry::OBJECT_SETS
            }

            /// Returns the message with this direction and procedure code.
            ///
            /// Returns `None` if the specification has no such message.
            pub fn object_set(
                direction: $crate::Direction,
                procedure_code: u8,
            ) -> Option<&'static $crate::ObjectSet> {
                $crate::protocol::object_set::<$protocol>(direction, procedure_code)
            }

            /// Returns the message with this name.
            ///
            /// Only letters and digits are compared, without case.
            pub fn object_set_named(name: &str) -> Option<&'static $crate::ObjectSet> {
                $crate::protocol::object_set_named::<$protocol>(name)
            }

            /// Returns the identifier and the name of each IE, sorted by identifier.
            pub fn ie_names() -> &'static [(u16, &'static str)] {
                crate::registry::IE_NAMES
            }

            /// Returns the criticality of an IE that is alone in a container, such as an
            /// item of a list.
            ///
            /// Returns `None` for other IEs, and for an IE that has several
            /// criticalities.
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
                extended: Option<&str>,
                octets: &'a [u8],
                lists: &'a mut $crate::protocol::__Lists,
            ) -> Option<Result<(Option<$crate::Error>, $crate::Faults), $crate::Error>> {
                crate::registry::decodes(id, extended, octets, lists)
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

/// `extract_ngap_ies!` and `extract_s1ap_ies!`.
///
/// They read the IEs of the fields in one pass, and decode each one once.
#[doc(hidden)]
#[macro_export]
macro_rules! __extract_ies {
    ($k:tt, $bindings:ident, $msg_var:expr, $msg:ident,
        $($kind:ident $name:ident : $ty:ty = $ie_name:ident ($bind:ident) $(=> $expr:expr)?),+
        $(,)?
    ) => {
        // The name is the type of what the IEs are read from, which has protocol IEs.
        $crate::protocol::__message_of_protocol_ies::<$k::$bindings::$msg<'_>>();
        // The object set of the message has each IE. An item, and not a `const` block, which
        // `cargo check` does not evaluate.
        $(
            const _: () = {
                $crate::protocol::__assigned::<$k::$bindings::$msg<'static>>(
                    <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                    concat!(
                        stringify!($msg),
                        " cannot have the IE ",
                        stringify!($ie_name),
                        ". To read it anyway, call `opt_ie::<ie::",
                        stringify!($ie_name),
                        ">()`"
                    ),
                );
            };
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

/// The parts of `__extract_ies!`: the value of a field, and the errors.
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

/// `build_ngap!` and `build_s1ap!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __build {
    ($k:tt, $bindings:ident, $name:literal, REJECT $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $msg, pdu($crate::Criticality::Reject), $($($ies)*)?)
    };
    ($k:tt, $bindings:ident, $name:literal, IGNORE $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $msg, pdu($crate::Criticality::Ignore), $($($ies)*)?)
    };
    ($k:tt, $bindings:ident, $name:literal, NOTIFY $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $msg, pdu($crate::Criticality::Notify), $($($ies)*)?)
    };
    // The criticality of the PDU is that of its procedure. A transfer has none.
    ($k:tt, $bindings:ident, $name:literal, $msg:ident $(, $($ies:tt)*)?) => {
        $crate::__build_pdu!($k, $bindings, $msg, built(), $($($ies)*)?)
    };
    // What is not written so, which says what is wrong.
    ($k:tt, $bindings:ident, $name:literal, $($other:tt)*) => {
        compile_error!(concat!(
            $name,
            " takes the message, after REJECT, IGNORE or NOTIFY for a PDU of another \
             criticality than its procedure, or the transfer, then each IE as `Name(value)`, \
             `OPT Name(option)` or `CRITICALITY Name(value)`"
        ))
    };
}

/// `__build!` with the criticality of the PDU as an expression.
#[doc(hidden)]
#[macro_export]
macro_rules! __build_pdu {
    ($k:tt, $bindings:ident, $msg:ident, $built:ident($($outer:expr)?), $($ies:tt)*) => {{
        // The message or the transfer is a container of protocol IEs.
        $crate::protocol::__message_of_protocol_ies::<$k::$bindings::$msg<'static>>();
        #[allow(unused_mut)]
        let mut _message = $crate::protocol::__Message::<
            <$k::$bindings::$msg<'static> as $crate::protocol::InProtocol>::Protocol,
        >::new();
        $crate::__build_ies!($k, $bindings, _message, $msg, $($ies)*);
        _message.$built::<$k::$bindings::$msg<'static>>($($outer)?)
    }};
}

/// Writes the IEs of a call of `__build!` one after the other.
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

/// The criticality of an IE in the object set of a message, as a constant. An IE that
/// the message cannot have does not compile, nor does it pass `cargo check`, which does not
/// evaluate a `const` block.
#[doc(hidden)]
#[macro_export]
macro_rules! __assigned_criticality {
    ($k:tt, $bindings:ident, $msg:ident, $ie_name:ident) => {{
        const ASSIGNED: $crate::Criticality =
            $crate::protocol::__assigned::<$k::$bindings::$msg<'static>>(
                <$k::ie::$ie_name as $crate::protocol::Ie>::ID,
                concat!(
                    stringify!($msg),
                    " cannot have the IE ",
                    stringify!($ie_name),
                    ". To send it anyway, write its criticality: `IGNORE ",
                    stringify!($ie_name),
                    "(..)`"
                ),
            );
        ASSIGNED
    }};
}

/// Finds the IE of a call of `__build!` that has a wrong syntax, and reports it.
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
            "expected `Name(value),`, `OPT Name(option),` or, with a criticality, \
             `IGNORE Name(value),`"
        )
    };
}

/// Converts a criticality of the registry.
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
