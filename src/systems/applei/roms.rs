use crate::roms::RomFile;

#[cfg(target_arch = "wasm32")]
use js_sys::{Reflect, Uint8Array};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};

/// The set of ROM files required to run an Apple I system.
pub struct AppleiSystemRoms {
  /// The entire 256 byte system monitor
  /// All hail woz, etc, etc.
  pub wozmon: RomFile,
}

impl AppleiSystemRoms {
  #[cfg(not(target_arch = "wasm32"))]
  pub fn from_disk() -> Self {
    use crate::roms::DiskLoadable;

    let wozmon = RomFile::from_file("applei/wozmon.bin");

    Self { wozmon }
  }

  #[cfg(target_arch = "wasm32")]
  pub fn from_jsvalue(value: &JsValue) -> Self {
    use crate::roms::JsValueLoadable;

    let wozmon = Reflect::get(value, &JsValue::from_str("char"))
      .unwrap()
      .dyn_into::<Uint8Array>()
      .unwrap();

    Self {
      wozmon: RomFile::from_uint8array(&wozmon),
    }
  }
}
