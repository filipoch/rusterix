/// Versioned reference editions grouped by category.
pub mod references {
    define_ref_editions! {
        cat021 {
            v1_4 => rusterix_generated::typed::cat021::r#ref::v1_4,
            v1_5 => rusterix_generated::typed::cat021::r#ref::v1_5,
        }
    }
    define_ref_editions! {
        cat048 {
            v1_11 => rusterix_generated::typed::cat048::r#ref::v1_11,
            v1_12 => rusterix_generated::typed::cat048::r#ref::v1_12,
            v1_13 => rusterix_generated::typed::cat048::r#ref::v1_13,
        }
    }
    define_ref_editions! {
        cat062 {
            v1_2 => rusterix_generated::typed::cat062::r#ref::v1_2,
            v1_3 => rusterix_generated::typed::cat062::r#ref::v1_3,
        }
    }
}
