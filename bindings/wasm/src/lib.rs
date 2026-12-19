//! kenning-engine for JavaScript and TypeScript (`@getkenning/engine`).
//!
//! The same API as the other SDKs (see `crates/kenning-ffi`), in camelCase.
//! Values cross as plain objects with generated TypeScript types; errors are
//! thrown as an `Error` named `KenningError` with a `code`.

use kenning_ffi as ffi;
use serde::Serialize;
use tsify::Tsify;
use wasm_bindgen::prelude::*;

/// An address found in a text. `start` and `end` index the text as
/// JavaScript does (UTF-16), so `text.slice(start, end)` is the address.
#[derive(Serialize, Tsify)]
pub struct Found {
    pub address: ffi::Address,
    /// The address as it appears in the text.
    pub text: String,
    pub start: u32,
    pub end: u32,
}

#[wasm_bindgen(typescript_custom_section)]
const ERROR_TYPES: &str = r#"
/** What `code` a thrown `KenningError` carries. */
export type KenningErrorCode = "notAnAddress" | "badChecksum" | "differentChains";
"#;

fn to_js<T: Serialize>(value: &T) -> JsValue {
    // json_compatible: None becomes null, as the generated types say.
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or_else(|e| JsValue::from(js_sys::Error::new(&e.to_string())))
}

fn error(e: ffi::KenningError) -> JsValue {
    let err = js_sys::Error::new(&e.to_string());
    err.set_name("KenningError");
    let (code, chain) = match e {
        ffi::KenningError::NotAnAddress => ("notAnAddress", None),
        ffi::KenningError::BadChecksum { chain } => ("badChecksum", Some(chain)),
        ffi::KenningError::DifferentChains => ("differentChains", None),
    };
    // Setting a property on a fresh Error object cannot fail.
    let _ = js_sys::Reflect::set(&err, &"code".into(), &code.into());
    if let Some(chain) = chain {
        let _ = js_sys::Reflect::set(&err, &"chain".into(), &chain.to_string().into());
    }
    err.into()
}

/// Parse and validate one address (surrounding whitespace is ignored).
/// Throws a `KenningError` if it is not one, or its checksum is wrong.
#[wasm_bindgen(js_name = parseAddress, unchecked_return_type = "Address")]
pub fn parse_address(input: String) -> Result<JsValue, JsValue> {
    ffi::parse_address(input).map(|a| to_js(&a)).map_err(error)
}

/// Every valid address in `text`, in order, without repeats.
#[wasm_bindgen(js_name = extractAddresses, unchecked_return_type = "Found[]")]
pub fn extract_addresses(text: String) -> JsValue {
    let found: Vec<Found> = ffi::extract_addresses(text)
        .into_iter()
        .map(|f| Found {
            address: f.address,
            text: f.text,
            start: f.utf16_start,
            end: f.utf16_end,
        })
        .collect();
    to_js(&found)
}

/// Compare `candidate` with `known`, character by character. Set
/// `isPublic` when `known` is a public label, which needs a longer match to
/// count as a lookalike.
#[wasm_bindgen(js_name = compareAddresses, unchecked_return_type = "Comparison")]
pub fn compare_addresses(candidate: String, known: String, is_public: Option<bool>) -> Result<JsValue, JsValue> {
    ffi::compare_addresses(candidate, known, is_public.unwrap_or(false))
        .map(|c| to_js(&c))
        .map_err(error)
}

/// The secret `text` holds, if it is one (a recovery phrase or a private
/// key), or null. Only the kind is reported, never the text.
#[wasm_bindgen(js_name = detectSecret, unchecked_return_type = "Secret | null")]
pub fn detect_secret(text: String) -> JsValue {
    to_js(&ffi::detect_secret(text))
}

/// The public labels built in: exchanges, tokens, contracts, programs.
#[wasm_bindgen(js_name = publicLabels, unchecked_return_type = "Label[]")]
pub fn public_labels() -> JsValue {
    to_js(&ffi::public_labels())
}

/// The thresholds the detection rules specify.
#[wasm_bindgen(js_name = defaultRules, unchecked_return_type = "Rules")]
pub fn default_rules() -> JsValue {
    to_js(&ffi::default_rules())
}

/// The addresses you know, to check new ones against.
///
/// Add the user's own addresses (address book, addresses they have paid)
/// and, if you like, the public labels; then `check` each address before it
/// is used.
#[wasm_bindgen]
pub struct KnownAddresses(ffi::KnownAddresses);

#[wasm_bindgen]
impl KnownAddresses {
    /// An empty set, with `rules` or the default ones.
    #[wasm_bindgen(constructor)]
    pub fn new(#[wasm_bindgen(unchecked_param_type = "Rules")] rules: Option<JsValue>) -> Result<KnownAddresses, JsValue> {
        let rules = match rules {
            Some(r) if !r.is_undefined() && !r.is_null() => Some(
                serde_wasm_bindgen::from_value::<ffi::Rules>(r)
                    .map_err(|e| JsValue::from(js_sys::Error::new(&format!("rules: {e}"))))?,
            ),
            _ => None,
        };
        Ok(KnownAddresses(ffi::KnownAddresses::with_rules(rules)))
    }

    /// Add an address with its label. Set `isPublic` for a public label
    /// rather than one of the user's own addresses. Returns false if the
    /// address was already there with a stronger entry (personal beats
    /// public). Throws a `KenningError` if it is not a valid address.
    pub fn add(&self, address: String, label: String, is_public: Option<bool>) -> Result<bool, JsValue> {
        self.0.add(address, label, is_public.unwrap_or(false)).map_err(error)
    }

    /// Add every built-in public label. Returns how many were added.
    #[wasm_bindgen(js_name = addPublicLabels)]
    pub fn add_public_labels(&self) -> u32 {
        self.0.add_public_labels()
    }

    /// How many addresses are known.
    #[wasm_bindgen(getter)]
    pub fn size(&self) -> u32 {
        self.0.len()
    }

    /// Check an address: known, a lookalike of something known, or new.
    /// Throws a `KenningError` if it is not a valid address.
    #[wasm_bindgen(unchecked_return_type = "Verdict")]
    pub fn check(&self, address: String) -> Result<JsValue, JsValue> {
        self.0.check(address).map(|v| to_js(&v)).map_err(error)
    }
}
