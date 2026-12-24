//! Internal macros that generate shared documentation and implementation.

/// Documents an item with a summary and one runnable example.
macro_rules! documented {
    ($doc:literal; $setup:literal; $ex:literal; $item:item) => {
        documented!(doc $doc; setup $setup; ex $ex; $item);
    };
    ($doc:literal; $ex:literal; $item:item) => {
        documented!(doc $doc; ex $ex; $item);
    };
    (doc $doc:literal; $(setup $setup:literal;)? ex $ex:literal; $item:item) => {
        #[doc = $doc]
        #[doc = ""]
        #[doc = "# Examples"]
        #[doc = ""]
        #[doc = "```"]
        $(#[doc = $setup])?
        #[doc = "# #[allow(unused_imports)] use guirs::*;"]
        #[doc = "# guirs::doctest::show(move |ui| {"]
        #[doc = $ex]
        #[doc = "# });"]
        #[doc = "```"]
        $item
    };
}

/// Documents a style method with the shared `Style` import.
macro_rules! style_set {
    ($doc:literal; $ex:literal; $item:item) => {
        style_set!(doc $doc; ex $ex; $item);
    };
    (doc $doc:literal; ex $ex:literal; $item:item) => {
        #[doc = $doc]
        #[doc = ""]
        #[doc = "# Examples"]
        #[doc = ""]
        #[doc = "```"]
        #[doc = "# #[allow(unused_imports)] use guirs::*;"]
        #[doc = "use guirs::Style;"]
        #[doc = ""]
        #[doc = $ex]
        #[doc = "```"]
        $item
    };
}

/// Documents a builder method that takes `self` and returns `Self`.
macro_rules! self_method {
    (self; doc $doc:literal; $(setup $setup:literal;)? ex $ex:literal; $name:ident($($arg:ident: $ty:ty),*) $body:block) => {
        documented!(doc $doc; $(setup $setup;)? ex $ex; pub fn $name(self, $($arg: $ty),*) -> Self $body);
    };
    (($($self:tt)+); doc $doc:literal; $(setup $setup:literal;)? ex $ex:literal; $name:ident($($arg:ident: $ty:ty),*) $body:block) => {
        documented!(doc $doc; $(setup $setup;)? ex $ex; pub fn $name($($self)+, $($arg: $ty),*) -> Self $body);
    };
}

/// Documents a builder method that takes `mut self` and returns `Self`.
macro_rules! mut_method {
    (($($self:tt)+); doc $doc:literal; $(setup $setup:literal;)? ex $ex:literal; $name:ident($($arg:ident: $ty:ty),*) $body:block) => {
        documented!(doc $doc; $(setup $setup;)? ex $ex; pub fn $name($($self)+, $($arg: $ty),*) -> Self $body);
    };
}

/// Documents an item with one fenced example.
macro_rules! fenced {
    (doc $doc:literal; tag $tag:literal; ex $ex:literal; $item:item) => {
        #[doc = $doc]
        #[doc = ""]
        #[doc = "# Examples"]
        #[doc = ""]
        #[doc = concat!("```", $tag)]
        #[doc = "# #[allow(unused_imports)] use guirs::*;"]
        #[doc = $ex]
        #[doc = "```"]
        $item
    };
    ($doc:literal; tag $tag:literal; $ex:literal; $item:item) => {
        #[doc = $doc]
        #[doc = ""]
        #[doc = "# Examples"]
        #[doc = ""]
        #[doc = concat!("```", $tag)]
        #[doc = "# #[allow(unused_imports)] use guirs::*;"]
        #[doc = $ex]
        #[doc = "```"]
        $item
    };
    ($doc:literal; $ex:literal; $item:item) => {
        fenced!(doc $doc; ex $ex; $item);
    };
    (doc $doc:literal; ex $ex:literal; $item:item) => {
        #[doc = $doc]
        #[doc = ""]
        #[doc = "# Examples"]
        #[doc = ""]
        #[doc = "```"]
        #[doc = "# #[allow(unused_imports)] use guirs::*;"]
        #[doc = $ex]
        #[doc = "```"]
        $item
    };
}
