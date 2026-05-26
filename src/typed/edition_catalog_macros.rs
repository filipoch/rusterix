macro_rules! define_cat_editions {
    (
        $cat_mod:ident {
            $($version:ident => ($generated:path, $generated_raw:path)),+ $(,)?
        }
    ) => {
        #[doc = concat!("Pinned typed CAT editions for `", stringify!($cat_mod), "`.")]
        pub mod $cat_mod {
            $(define_typed_edition!($version, $generated, $generated_raw);)+
        }
    };
}

macro_rules! define_cat_ref_editions {
    (
        $cat_mod:ident, $default_ref_generated:path {
            $($version:ident => ($generated:path, $generated_raw:path)),+ $(,)?
        }
    ) => {
        #[doc = concat!(
            "Pinned typed CAT editions with Reserved Expansion Field support for `",
            stringify!($cat_mod),
            "`."
        )]
        pub mod $cat_mod {
            $(
                define_typed_edition!(
                    $version,
                    $generated,
                    $generated_raw,
                    $default_ref_generated
                );
            )+
        }
    };
}

macro_rules! define_ref_editions {
    (
        $cat_mod:ident {
            $($version:ident => $generated:path),+ $(,)?
        }
    ) => {
        #[doc = concat!("Pinned typed reference editions for `", stringify!($cat_mod), "`.")]
        pub mod $cat_mod {
            $(define_typed_reference_edition!($version, $generated);)+
        }
    };
}

macro_rules! latest_cat_bindings {
    ($($cat_mod:ident => $version:ident),+ $(,)?) => {
        $(
            #[doc = concat!("Latest typed binding facade for `", stringify!($cat_mod), "`.")]
            pub use editions::$cat_mod::$version as $cat_mod;
        )+
    };
}
