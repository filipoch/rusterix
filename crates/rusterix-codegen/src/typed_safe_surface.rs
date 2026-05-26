#[derive(Debug, Clone, Default)]
pub(crate) struct TypedSafeModuleSpec {
    pub(crate) typed_record_extra_impls: Vec<String>,
    pub(crate) typed_record_builder_entry_impl: Option<String>,
    pub(crate) typed_record_builder_helpers: Vec<TypedBuilderHelperSpec>,
    pub(crate) typed_record_editor_helpers: Vec<TypedBuilderHelperSpec>,
}

#[derive(Debug, Clone)]
pub(crate) struct TypedBuilderHelperSpec {
    pub(crate) type_name: String,
    pub(crate) entry_method: String,
    pub(crate) methods: Vec<TypedBuilderHelperMethodSpec>,
}

#[derive(Debug, Clone)]
pub(crate) struct TypedBuilderHelperMethodSpec {
    pub(crate) docs: String,
    pub(crate) signature: String,
    pub(crate) name: String,
    pub(crate) args: Vec<String>,
    pub(crate) nested_builder_target_output_path: Option<String>,
}
