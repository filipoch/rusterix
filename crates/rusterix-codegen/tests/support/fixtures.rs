use serde_json::{Value, json};

pub fn raw_content_rule() -> Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "ContentRaw",
            "contents": []
        }
    })
}

pub fn raw_element_rule(bit_size: u32) -> Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "Element",
            "contents": {
                "bitSize": bit_size,
                "rule": raw_content_rule()
            }
        }
    })
}

pub fn quantity_element_rule(bit_size: u32, unit: &str) -> Value {
    json!({
        "tag": "ContextFree",
        "contents": {
            "tag": "Element",
            "contents": {
                "bitSize": bit_size,
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "ContentQuantity",
                        "contents": {
                            "constraints": [{"tag": "LessThanOrEqualTo", "contents": {"tag": "NumInt", "contents": 100}}],
                            "lsb": {"tag": "NumInt", "contents": 1},
                            "signedness": {"tag": "Unsigned", "contents": []},
                            "unit": unit
                        }
                    }
                }
            }
        }
    })
}

pub fn typed_ir_variation_fixture_spec() -> Value {
    json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Typed variation fixture",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [
                    {"tag": "UapItem", "contents": "type"},
                    {"tag": "UapItem", "contents": "Type"},
                    {"tag": "UapItem", "contents": "CMP"},
                    {"tag": "UapItem", "contents": "EXT"},
                    {"tag": "UapItem", "contents": "RRG"},
                    {"tag": "UapItem", "contents": "RFX"},
                    {"tag": "UapItem", "contents": "EXP"},
                    {"tag": "UapItem", "contents": "9DEP"}
                ]
            },
            "catalogue": [
                {
                    "name": "type",
                    "title": "  Fixed   Item  ",
                    "documentation": {"definition": "ignored", "description": null, "remark": null},
                    "rule": quantity_element_rule(8, "s")
                },
                {
                    "name": "Type",
                    "title": "",
                    "documentation": {"definition": "  Group\n   definition  ", "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Group",
                            "contents": [
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "type",
                                        "title": "  Field  title ",
                                        "documentation": {"definition": "field-definition", "description": null, "remark": null},
                                        "rule": raw_element_rule(8)
                                    }
                                }
                            ]
                        }
                    }
                },
                {
                    "name": "CMP",
                    "title": "Compound item",
                    "documentation": {"definition": null, "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Compound",
                            "contents": [
                                {
                                    "name": "sub-one",
                                    "documentation": {"definition": "compound child", "description": null, "remark": null},
                                    "rule": raw_element_rule(8)
                                }
                            ]
                        }
                    }
                },
                {
                    "name": "EXT",
                    "title": "Extended item",
                    "documentation": {"definition": null, "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Extended",
                            "contents": [
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "flag",
                                        "documentation": {"definition": "extended child", "description": null, "remark": null},
                                        "rule": raw_element_rule(1)
                                    }
                                },
                                {"tag": "Spare", "contents": 6},
                                // `null` marks the FX bit, closing the group at one octet.
                                null
                            ]
                        }
                    }
                },
                {
                    "name": "RRG",
                    "title": "Repetitive regular",
                    "documentation": {"definition": null, "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Repetitive",
                            "contents": {
                                "type": {"tag": "RepetitiveRegular", "contents": {"byteSize": 1}},
                                "variation": {"tag": "Element", "contents": {"bitSize": 8, "rule": raw_content_rule()}}
                            }
                        }
                    }
                },
                {
                    "name": "RFX",
                    "title": "Repetitive fx",
                    "documentation": {"definition": null, "description": null, "remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Repetitive",
                            "contents": {
                                "type": {"tag": "RepetitiveFx", "contents": []},
                                "variation": {"tag": "Element", "contents": {"bitSize": 7, "rule": raw_content_rule()}}
                            }
                        }
                    }
                },
                {
                    "name": "EXP",
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Explicit",
                            "contents": {"tag": "SpecialPurpose", "contents": []}
                        }
                    }
                },
                {
                    "name": "9DEP",
                    "documentation": {"definition": null, "description": "  dependent  item  ", "remark": null},
                    "rule": {
                        "tag": "Dependent",
                        "contents": {
                            "path": [["type"]],
                            "cases": [
                                [
                                    ["unused-case"],
                                    {
                                        "tag": "Group",
                                        "contents": [
                                            {
                                                "tag": "Item",
                                                "contents": {
                                                    "name": "case",
                                                    "documentation": {"definition": "case field", "description": null, "remark": null},
                                                    "rule": raw_element_rule(8)
                                                }
                                            }
                                        ]
                                    }
                                ]
                            ],
                            "default": {
                                "tag": "Group",
                                "contents": [
                                    {
                                        "tag": "Item",
                                        "contents": {
                                            "name": "default",
                                            "documentation": {"definition": "default field", "description": null, "remark": null},
                                            "rule": raw_element_rule(8)
                                        }
                                    }
                                ]
                            }
                        }
                    }
                }
            ]
        }
    })
}

pub fn cat_two_item_fixture_spec() -> Value {
    json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": "Example",
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {
                "tag": "Uap",
                "contents": [
                    {"tag": "UapItem", "contents": "010"},
                    {"tag": "UapItem", "contents": "SP"}
                ]
            },
            "catalogue": [
                {
                    "name": "010",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Group",
                            "contents": [
                                {
                                    "tag": "Item",
                                    "contents": {
                                        "name": "A",
                                        "rule": {
                                            "tag": "ContextFree",
                                            "contents": {
                                                "tag": "Element",
                                                "contents": {
                                                    "bitSize": 8,
                                                    "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                                                }
                                            }
                                        }
                                    }
                                }
                            ]
                        }
                    }
                },
                {
                    "name": "SP",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Explicit",
                            "contents": {"tag": "SpecialPurpose", "contents": []}
                        }
                    }
                }
            ]
        }
    })
}

pub fn cat_single_item_fixture_spec(title: &str) -> Value {
    json!({
        "tag": "AsterixBasic",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 32},
            "title": title,
            "date": {"year": 2024, "month": 1, "day": 1},
            "preamble": "",
            "uap": {"tag": "Uap", "contents": [{"tag": "UapItem", "contents": "010"}]},
            "catalogue": [{
                "name": "010",
                "documentation": {"remark": null},
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Element",
                        "contents": {
                            "bitSize": 8,
                            "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                        }
                    }
                }
            }]
        }
    })
}

pub fn ref_single_item_fixture_spec(title: &str) -> Value {
    json!({
        "tag": "AsterixExpansion",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 13},
            "title": title,
            "date": {"year": 2024, "month": 12, "day": 1},
            "fspecByteSize": 1,
            "items": [{
                "name": "MD5",
                "documentation": {"remark": null},
                "rule": {
                    "tag": "ContextFree",
                    "contents": {
                        "tag": "Element",
                        "contents": {
                            "bitSize": 8,
                            "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                        }
                    }
                }
            }]
        }
    })
}

pub fn ref_two_item_fixture_spec(title: &str) -> Value {
    json!({
        "tag": "AsterixExpansion",
        "contents": {
            "category": 48,
            "edition": {"major": 1, "minor": 13},
            "title": title,
            "date": {"year": 2024, "month": 12, "day": 1},
            "fspecByteSize": 1,
            "items": [
                {
                    "name": "MD5",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Element",
                            "contents": {
                                "bitSize": 8,
                                "rule": {"tag": "ContextFree", "contents": {"tag": "ContentRaw", "contents": []}}
                            }
                        }
                    }
                },
                {
                    "name": "ERR",
                    "documentation": {"remark": null},
                    "rule": {
                        "tag": "ContextFree",
                        "contents": {
                            "tag": "Explicit",
                            "contents": {"tag": "ReservedExpansion", "contents": []}
                        }
                    }
                }
            ]
        }
    })
}
