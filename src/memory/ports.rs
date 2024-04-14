/// A Port that can be read from, written to, reset, or polled for interrupts.
/// Used in the MOS 6520 PIA and the 6522 VIA.
pub trait Port {
  /// Read a byte from the port's data lines. This is implementation-defined,
  /// and may have side effects.
  fn read_data(&mut self) -> u8;

  /// Write a byte to the port. This is implementation-defined.
  fn write_data(&mut self, value: u8);

  /// Poll the port's control lines. This is implementation-defined.
  fn read_control(&mut self, cycles_since_poll: u64, total_cycle_count: u64) -> (bool, bool);

  /// Write to the port's CX2 line (CA2 or CB2). This is implementation-defined.
  fn write_cx2(&mut self, value: bool);

  /// Reset the port to its initial state, analogous to a system reboot.
  fn reset(&mut self);
}

/// A Port that does nothing.
#[derive(Default)]
pub struct NullPort {
  warn: Option<&'static str>,
}

impl NullPort {
  /// Create a new NullPort that will not warn when read or written to.
  pub fn new() -> Self {
    Self { warn: None }
  }

  /// Create a new NullPort that will warn when read or written to.
  pub fn with_warnings(message: &'static str) -> Self {
    Self {
      warn: Some(message),
    }
  }
}

impl Port for NullPort {
  fn read_data(&mut self) -> u8 {
    if let Some(message) = self.warn {
      println!("attempted to read from null port {} data", message);
    }
    0
  }

  fn write_data(&mut self, _value: u8) {
    if let Some(message) = self.warn {
      println!("attempted to write to null port {} data", message);
    }
  }

  fn read_control(&mut self, _cycles_since_poll: u64, _total_cycle_count: u64) -> (bool, bool) {
    (false, false)
  }

  fn write_cx2(&mut self, _value: bool) {
    if let Some(message) = self.warn {
      println!("attempted to write to null port {} control line 2", message);
    }
  }

  fn reset(&mut self) {}
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_null() {
    let mut port = NullPort::new();
    assert_eq!(port.read_data(), 0);
    port.write_data(0x12);
    assert_eq!(port.read_data(), 0);
  }
}
