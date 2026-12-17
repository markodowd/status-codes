/// Defines a protocol's status code constants, its `CODES` list and its
/// `reason_phrase` function from a single list, so they can't drift apart.
///
/// Each entry is `NAME = code, "Reason Phrase";`, optionally preceded by doc
/// comments.
macro_rules! status_codes {
    (
        $(
            $(#[$attr:meta])*
            $name:ident = $code:literal, $phrase:literal;
        )*
    ) => {
        $(
            #[doc = concat!("`", $code, "` ", $phrase, ".")]
            #[doc = ""]
            $(#[$attr])*
            pub const $name: u16 = $code;
        )*

        /// Every code defined in this module, in ascending order.
        pub const CODES: &[u16] = &[$($code),*];

        /// Returns the reason phrase for `code`, or `None` if `code` is not
        /// one of the codes defined in this module.
        pub const fn reason_phrase(code: u16) -> Option<&'static str> {
            match code {
                $( $code => Some($phrase), )*
                _ => None,
            }
        }
    };
}
