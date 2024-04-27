use crate::memory::{mos652x::Port, ActiveInterrupt, Memory};

// MOS 6520

/// The registers associated with a single port in a MOS 6520 PIA.
struct PiaPortRegisters {
  /// The port itself.
  port: Box<dyn Port>,

  /// If the DDR is write, the current written value.
  writes: u8,

  /// Data direction register. Each bit controls whether the line is an input (0) or output (1)
  ddr: u8,

  /// Control register. Each bit has a specific function.
  pub control: u8,

  /// Previous state of the CX1 and CX2 lines (if any). Used to detect rising and falling edges.
  cx_lines: Option<(bool, bool)>,
}

impl PiaPortRegisters {
  /// Create a new PortRegisters with the given port.
  pub fn new(port: Box<dyn Port>) -> Self {
    Self {
      port,
      writes: 0,
      ddr: 0,
      control: 0,
      cx_lines: None,
    }
  }

  /// Read from either the port or the DDR, depending on the DDR_SELECT bit in
  /// the control register.
  /// When reading the port, bor each bit, if the DDR is set to read, this
  /// reads directly from the port. If the DDR is set to write, this reads from
  /// the written value.
  pub fn read(&mut self) -> u8 {
    if self.control & pia_control_bits::DDR_SELECT != 0 {
      (self.port.read_data() & !self.ddr) | (self.writes & self.ddr)
    } else {
      self.ddr
    }
  }

  /// Write to either the port or the DDR, depending on the DDR_SELECT bit in
  /// the control register.
  /// Respects the DDR, so if a bit in the DDR is set to read, then that bit
  /// will not be written.
  pub fn write(&mut self, value: u8) {
    if self.control & pia_control_bits::DDR_SELECT != 0 {
      self.writes = value;
      self.port.write_data(value & self.ddr);
    } else {
      self.ddr = value;
    }
  }

  /// Poll the underlying port for interrupts.
  pub fn poll(&mut self, cycles_since_poll: u64, total_cycle_count: u64) -> bool {
    let (cx1, cx2) = self.port.read_control(cycles_since_poll, total_cycle_count);

    let mut interrupt = false;

    if let Some((prev_cx1, prev_cx2)) = self.cx_lines {
      // CX1
      if cx1 != prev_cx1 {
        let direction = self.control & pia_control_bits::C1_ACTIVE_TRANSITION;
        if (direction == 0 && !cx1) || (direction != 0 && cx1) {
          // matching edge detected
          self.control |= pia_control_bits::C1_ACTIVE_TRANSITION_FLAG;

          if self.control & pia_control_bits::C1_INTERRUPT_ENABLE != 0 {
            interrupt = true;
          }
        }
      }

      // CX2
      if (pia_control_bits::C2_DIRECTION & self.control) != 0 {
        // input
        if cx2 != prev_cx2 {
          let direction = self.control & pia_control_bits::C2_INPUT_ACTIVE_TRANSITION;
          if (direction == 0 && !cx2) || (direction != 0 && cx2) {
            // matching edge detected
            self.control |= pia_control_bits::C2_ACTIVE_TRANSITION_FLAG;

            if self.control & pia_control_bits::C2_INPUT_INTERRUPT_ENABLE != 0 {
              interrupt = true;
            }
          }
        }
      }
    }

    self.cx_lines = Some((cx1, cx2));
    interrupt
  }

  /// Reset the DDR, control register, and underlying port.
  pub fn reset(&mut self) {
    self.ddr = 0;
    self.control = 0;

    self.port.reset();
  }
}

#[allow(dead_code)]
/// The meanings of each bit in the control register.
pub mod pia_control_bits {
  pub const C1_ACTIVE_TRANSITION_FLAG: u8 = 0b10000000;
  pub const C2_ACTIVE_TRANSITION_FLAG: u8 = 0b01000000;
  pub const C2_DIRECTION: u8 = 0b00100000; // 1 = output, 0 = input
  pub const C2_OUTPUT_MANUAL: u8 = 0b00010000; // 0 = pulse, 1 = manual
  pub const C2_OUTPUT_TYPE: u8 = 0b00001000; // just read the datasheet for this one
  pub const C2_INPUT_ACTIVE_TRANSITION: u8 = 0b00010000; // 0 = negative (falling), 1 = positive (rising)
  pub const C2_INPUT_INTERRUPT_ENABLE: u8 = 0b00001000; // 0 = disable IRQs, 1 = enable IRQs
  pub const DDR_SELECT: u8 = 0b00000100; // enable accessing DDR
  pub const C1_ACTIVE_TRANSITION: u8 = 0b0000010; // 0 = negative (falling), 1 = positive (rising)
  pub const C1_INTERRUPT_ENABLE: u8 = 0b00000001; // 0 = disable IRQs, 1 = enable IRQs
}

/// The MOS 6520 Peripheral Interface Adapter (PIA), containing two ports and
/// some control lines.
pub struct Pia {
  a: PiaPortRegisters,
  b: PiaPortRegisters,
  interrupt_connected: bool,
}

impl Pia {
  /// Create a new PIA with the two given port implementations.
  pub fn new(a: Box<dyn Port>, b: Box<dyn Port>, interrupt_connected: bool) -> Self {
    Self {
      a: PiaPortRegisters::new(a),
      b: PiaPortRegisters::new(b),
      interrupt_connected,
    }
  }
}

impl Memory for Pia {
  fn read(&mut self, address: u16) -> u8 {
    match address % 0x04 {
      0x00 => self.a.read(),
      0x01 => self.a.control,
      0x02 => self.b.read(),
      0x03 => self.b.control,
      _ => unreachable!(),
    }
  }

  fn write(&mut self, address: u16, value: u8) {
    match address % 0x04 {
      0x00 => self.a.write(value),
      0x01 => {
        self.a.control = value;
        if self.a.control & pia_control_bits::C2_DIRECTION != 0 {
          self
            .a
            .port
            .write_cx2(self.a.control & pia_control_bits::C2_OUTPUT_TYPE != 0);
        }
      }
      0x02 => self.b.write(value),
      0x03 => {
        self.b.control = value;
        if self.b.control & pia_control_bits::C2_DIRECTION != 0 {
          self
            .b
            .port
            .write_cx2(self.b.control & pia_control_bits::C2_OUTPUT_TYPE != 0);
        }
      }
      _ => unreachable!(),
    }
  }

  fn reset(&mut self) {
    self.a.reset();
    self.b.reset();
  }

  fn poll(&mut self, cycles_since_poll: u64, total_cycle_count: u64) -> ActiveInterrupt {
    let a = self.a.poll(cycles_since_poll, total_cycle_count);
    let b = self.b.poll(cycles_since_poll, total_cycle_count);

    if self.interrupt_connected && (a || b) {
      ActiveInterrupt::IRQ
    } else {
      ActiveInterrupt::None
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::memory::mos652x::NullPort;

  use super::*;

  #[test]
  fn test_read() {
    let mut pia = Pia::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // deselect the DDR
    pia.write(0x01, pia_control_bits::DDR_SELECT);

    assert_eq!(0, pia.read(0x00));
    assert_eq!(pia_control_bits::DDR_SELECT, pia.read(0x01));
    assert_eq!(0, pia.read(0x02));
    assert_eq!(0, pia.read(0x03));

    // wraps around
    assert_eq!(0, pia.read(0x04));

    // select the DDR
    pia.write(0x01, 0);

    assert_eq!(0, pia.read(0x00));
    assert_eq!(0, pia.read(0x01));
    assert_eq!(0, pia.read(0x02));
    assert_eq!(0, pia.read(0x03));
  }

  #[test]
  fn test_write() {
    let mut pia = Pia::new(Box::new(NullPort::new()), Box::new(NullPort::new()), true);

    // deselect the DDR
    pia.write(0x01, pia_control_bits::DDR_SELECT);

    // writes without DDR shouldn't be reflected in reads
    pia.write(0x00, 0b10101010);
    assert_eq!(0, pia.read(0x00));

    // write to the DDR
    pia.write(0x01, 0);
    pia.write(0x00, 0b11110000);

    // now, our past writes should be reflected in reads
    // (masked by the DDR)
    pia.write(0x01, pia_control_bits::DDR_SELECT);
    assert_eq!(0b10100000, pia.read(0x00));
    assert_eq!(pia_control_bits::DDR_SELECT, pia.read(0x01));

    // and future writes should be reflected in reads
    pia.write(0x00, 0b01010101);
    assert_eq!(0b01010000, pia.read(0x00));
  }
}
