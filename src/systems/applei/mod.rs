use crate::cpu::{MemoryIO, Mos6502, Mos6502Variant};
use crate::keyboard::{KeyAdapter, KeyMappingStrategy, SymbolAdapter};
use crate::memory::mos652x::{Pia, Via};
use crate::memory::{BlockMemory, BranchMemory, NullMemory, NullPort, Port, SystemInfo};
use crate::platform::{Color, PlatformProvider, TextPlatform, WindowConfig};
use crate::systems::{System, SystemBuilder};
use crate::trace::TraceHandler;
use instant::Instant;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
mod roms;
pub use roms::AppleiSystemRoms;
mod keyboard;
//pub use keyboard::AppleiKeys;
use std::io::stdout;

//use self::keyboard::AppleiVirtualAdapter;

const WIDTH: u32 = 40;
const HEIGHT: u32 = 24;
const CHAR_WIDTH: u32 = 5;
const CHAR_HEIGHT: u32 = 8;

const KBD_REG: u16 = 0xD010;
const KBDCTR_REG: u16 = 0xD011;
const DSP_REG: u16 = 0xD012;
const DSPCTR_REG: u16 = 0xD013;

//const VRAM_SIZE: usize = WIDTH * HEIGHT * CHAR_WIDTH * CHAR_HEIGHT; //that's multiplication babey!

pub struct KBD {
  ascii_code: Rc<Cell<u8>>,
  new_data: bool,
}
impl KBD {
  pub fn new() -> Self {
    Self {
      ascii_code: Rc::new(Cell::new(0x4D)),
      new_data: false,
    }
  }
}

impl Port for KBD {
  fn read(&mut self) -> u8 {
    self.new_data = false;
    //self.ascii_code.get() //what is this, java?
    0xC0
  }

  fn write(&mut self, value: u8) {
    self.new_data = true;
    self.ascii_code.set(value);
  }

  fn poll(&mut self, _cycles: u32, info: &SystemInfo) -> bool {
    self.new_data
  }

  fn reset(&mut self) {
    self.ascii_code.set(0);
  }
}

pub struct DSP {
  ascii_code: Rc<Cell<u8>>,
  new_data: bool,
}
impl DSP {
  pub fn new() -> Self {
    Self {
      ascii_code: Rc::new(Cell::new(0)),
      new_data: false,
    }
  }
}
impl Port for DSP {
  fn read(&mut self) -> u8 {
    self.new_data = false;
    self.ascii_code.get() //what is this, java?
  }

  fn write(&mut self, value: u8) {
    self.new_data = true;
    self.ascii_code.set(value);
    //not sure we need this
  }

  fn poll(&mut self, _cycles: u32, info: &SystemInfo) -> bool {
    self.new_data
  }

  fn reset(&mut self) {
    self.ascii_code.set(0);
  }
}

/// Configuration for an Apple I system.
pub struct AppleiSystemConfig {
  pub mapping: KeyMappingStrategy,
}

/// A factory for the Apple I
pub struct AppleiSystemBuilder;

impl SystemBuilder<AppleiSystem, AppleiSystemRoms, AppleiSystemConfig> for AppleiSystemBuilder {
  fn build(
    roms: AppleiSystemRoms,
    config: AppleiSystemConfig,
    platform: Arc<dyn PlatformProvider>,
  ) -> Box<dyn System> {
    platform.request_window(WindowConfig::new(
      WIDTH * CHAR_WIDTH,
      HEIGHT * CHAR_HEIGHT,
      2.0,
    ));

    let ram = BlockMemory::ram(0x1000);
    let wozmon = BlockMemory::from_file(0x100, roms.wozmon);

    let KBD = KBD::new();
    let DSP = DSP::new();
    let pia = Pia::new(Box::new(KBD), Box::new(DSP));

    let memory = BranchMemory::new()
      .map(0x0000, ram)
      .map(0xD010, pia)
      .map(0xFF00, wozmon);

    let cpu = Mos6502::new(memory, Mos6502Variant::NMOS);
    Box::new(AppleiSystem { cpu })
  }
}

/// The Apple I system.
pub struct AppleiSystem {
  cpu: Mos6502,
}

impl System for AppleiSystem {
  fn attach_trace_handler(&mut self, handler: Box<dyn TraceHandler>) {
    self.cpu.attach_trace_handler(handler);
  }

  fn tick(&mut self) -> Duration {
    Duration::from_secs_f64(1.0 / 1_022_727.0) * self.cpu.tick() as u32
  }

  fn reset(&mut self) {
    self.cpu.reset();
  }

  fn render(&mut self, framebuffer: &mut [u8], config: WindowConfig) {
    if (self.cpu.read(DSPCTR_REG) & (1 << 7)) > 0 {
      print!("{}", self.cpu.read(DSP_REG) as char);
    }
  }
}
