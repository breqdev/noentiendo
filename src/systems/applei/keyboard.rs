use serde::{Deserialize, Serialize};

use crate::keyboard::{KeyAdapter, KeyPosition, KeyState, KeySymbol, VirtualKey};

/// The keys found on the Applei's "Graphics" keyboard.
/// Source: <https://commons.wikimedia.org/wiki/File:Applei_Keyboard.svg>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AppleiKeys {
  Exclamation,
  DoubleQuote,
  Hash,
  Dollar,
  Percent,
  Apostrophe,
  Ampersand,
  Backslash,
  LeftParen,
  RightParen,
  LeftArrow, // doesn't move cursor, literally types "<-"

  Q,
  W,
  E,
  R,
  T,
  Y,
  U,
  I,
  O,
  P,
  UpArrow, // literally types "^"

  A,
  S,
  D,
  F,
  G,
  H,
  J,
  K,
  L,
  Colon,
  Return,

  Z,
  X,
  C,
  V,
  B,
  N,
  M,
  Comma,
  Semicolon,
  Question,

  LShift,
  Reverse,
  At,
  LeftBracket,
  RightBracket,
  Space,
  LessThan,
  GreaterThan,
  RunStop,
  RShift,

  ClrHome,
  CursorUpDown,
  CursorLeftRight,
  InsertDelete,
  Num7,
  Num8,
  Num9,
  NumDivide,
  Num4,
  Num5,
  Num6,
  NumMultiply,
  Num1,
  Num2,
  Num3,
  NumPlus,
  Num0,
  NumPeriod,
  NumMinus,
  NumEquals,

  Unused,
}

/// The keyboard matrix for the Applei's "Graphics" keyboard.
/// Source: <https://www.lemon64.com/forum/viewtopic.php?t=68210&sid=8b976b9f8699fc3588c5622b43a1f4b1>
pub const KEYBOARD_MAPPING: [[AppleiKeys; 8]; 10] = {
  use AppleiKeys::*;

  [
    [
      Exclamation,
      Hash,
      Percent,
      Ampersand,
      LeftParen,
      LeftArrow,
      ClrHome,
      CursorLeftRight,
    ],
    [
      DoubleQuote,
      Dollar,
      Apostrophe,
      Backslash,
      RightParen,
      Unused,
      CursorUpDown,
      InsertDelete,
    ],
    [Q, E, T, U, O, UpArrow, Num7, Num9],
    [W, R, Y, I, P, Unused, Num8, NumDivide],
    [A, D, G, J, L, Unused, Num4, Num6],
    [S, F, H, K, Colon, Unused, Num5, NumMultiply],
    [Z, C, B, M, Semicolon, Return, Num1, Num3],
    [X, V, N, Comma, Question, Unused, Num2, NumPlus],
    [
      LShift,
      At,
      RightBracket,
      Unused,
      GreaterThan,
      RShift,
      Num0,
      NumMinus,
    ],
    [
      Reverse,
      LeftBracket,
      Space,
      LessThan,
      RunStop,
      Unused,
      NumPeriod,
      NumEquals,
    ],
  ]
};

/// An adapter that maps standard keyboard positions to keys on the Applei's "Graphics" keyboard.
pub struct AppleiKeyboardAdapter;

impl KeyAdapter<KeyPosition, AppleiKeys> for AppleiKeyboardAdapter {
  fn map(state: &KeyState<KeyPosition>) -> KeyState<AppleiKeys> {
    let mut mapped = KeyState::new();

    for symbol in state.pressed() {
      use KeyPosition::*;

      mapped.press(match symbol {
        Digit0 => AppleiKeys::Num0,
        Digit1 => AppleiKeys::Num1,
        Digit2 => AppleiKeys::Num2,
        Digit3 => AppleiKeys::Num3,
        Digit4 => AppleiKeys::Num4,
        Digit5 => AppleiKeys::Num5,
        Digit6 => AppleiKeys::Num6,
        Digit7 => AppleiKeys::Num7,
        Digit8 => AppleiKeys::Num8,
        Digit9 => AppleiKeys::Num9,

        A => AppleiKeys::A,
        B => AppleiKeys::B,
        C => AppleiKeys::C,
        D => AppleiKeys::D,
        E => AppleiKeys::E,
        F => AppleiKeys::F,
        G => AppleiKeys::G,
        H => AppleiKeys::H,
        I => AppleiKeys::I,
        J => AppleiKeys::J,
        K => AppleiKeys::K,
        L => AppleiKeys::L,
        M => AppleiKeys::M,
        N => AppleiKeys::N,
        O => AppleiKeys::O,
        P => AppleiKeys::P,
        Q => AppleiKeys::Q,
        R => AppleiKeys::R,
        S => AppleiKeys::S,
        T => AppleiKeys::T,
        U => AppleiKeys::U,
        V => AppleiKeys::V,
        W => AppleiKeys::W,
        X => AppleiKeys::X,
        Y => AppleiKeys::Y,
        Z => AppleiKeys::Z,

        Minus => AppleiKeys::NumMinus,
        Equals => AppleiKeys::NumEquals,
        LeftBracket => AppleiKeys::LeftBracket,
        RightBracket => AppleiKeys::RightBracket,
        Backslash => AppleiKeys::Backslash,
        Semicolon => AppleiKeys::Semicolon,
        Apostrophe => AppleiKeys::Apostrophe,
        Enter => AppleiKeys::Return,

        LShift => AppleiKeys::LShift,
        RShift => AppleiKeys::RShift,
        Comma => AppleiKeys::Comma,
        Period => AppleiKeys::NumPeriod,
        Slash => AppleiKeys::NumDivide,

        Space => AppleiKeys::Space,
        Backspace => AppleiKeys::InsertDelete,

        _ => continue,
      })
    }

    mapped
  }
}

/// An adapter that maps keyboard symbols to keys on the Applei's "Graphics" keyboard.
pub struct AppleiSymbolAdapter;

impl KeyAdapter<KeySymbol, AppleiKeys> for AppleiSymbolAdapter {
  fn map(state: &KeyState<KeySymbol>) -> KeyState<AppleiKeys> {
    let mut mapped = KeyState::new();

    if state.is_pressed(KeySymbol::UpArrow) || state.is_pressed(KeySymbol::LeftArrow) {
      mapped.press(AppleiKeys::LShift);

      if state.is_pressed(KeySymbol::UpArrow) {
        mapped.press(AppleiKeys::CursorUpDown);
      }
      if state.is_pressed(KeySymbol::LeftArrow) {
        mapped.press(AppleiKeys::CursorLeftRight);
      }

      return mapped;
    }

    for symbol in state.pressed() {
      use KeySymbol::*;

      mapped.press(match symbol {
        Char('!') => AppleiKeys::Exclamation,
        Char('"') => AppleiKeys::DoubleQuote,
        Char('#') => AppleiKeys::Hash,
        Char('$') => AppleiKeys::Dollar,
        Char('%') => AppleiKeys::Percent,
        Char('\'') => AppleiKeys::Apostrophe,
        Char('&') => AppleiKeys::Ampersand,
        Char('(') => AppleiKeys::LeftParen,
        Char(')') => AppleiKeys::RightParen,
        // TODO: Left Arrow
        Home => AppleiKeys::ClrHome,
        DownArrow => AppleiKeys::CursorUpDown,
        RightArrow => AppleiKeys::CursorLeftRight,
        Backspace => AppleiKeys::InsertDelete,

        Char('q') | Char('Q') => AppleiKeys::Q,
        Char('w') | Char('W') => AppleiKeys::W,
        Char('e') | Char('E') => AppleiKeys::E,
        Char('r') | Char('R') => AppleiKeys::R,
        Char('t') | Char('T') => AppleiKeys::T,
        Char('y') | Char('Y') => AppleiKeys::Y,
        Char('u') | Char('U') => AppleiKeys::U,
        Char('i') | Char('I') => AppleiKeys::I,
        Char('o') | Char('O') => AppleiKeys::O,
        Char('p') | Char('P') => AppleiKeys::P,
        Char('^') => AppleiKeys::UpArrow,

        Char('7') => AppleiKeys::Num7,
        Char('8') => AppleiKeys::Num8,
        Char('9') => AppleiKeys::Num9,
        Char('/') => AppleiKeys::NumDivide,

        Char('a') | Char('A') => AppleiKeys::A,
        Char('s') | Char('S') => AppleiKeys::S,
        Char('d') | Char('D') => AppleiKeys::D,
        Char('f') | Char('F') => AppleiKeys::F,
        Char('g') | Char('G') => AppleiKeys::G,
        Char('h') | Char('H') => AppleiKeys::H,
        Char('j') | Char('J') => AppleiKeys::J,
        Char('k') | Char('K') => AppleiKeys::K,
        Char('l') | Char('L') => AppleiKeys::L,
        Char(':') => AppleiKeys::Colon,
        Return => AppleiKeys::Return,

        Char('4') => AppleiKeys::Num4,
        Char('5') => AppleiKeys::Num5,
        Char('6') => AppleiKeys::Num6,
        Char('*') => AppleiKeys::NumMultiply,

        Char('z') | Char('Z') => AppleiKeys::Z,
        Char('x') | Char('X') => AppleiKeys::X,
        Char('c') | Char('C') => AppleiKeys::C,
        Char('v') | Char('V') => AppleiKeys::V,
        Char('b') | Char('B') => AppleiKeys::B,
        Char('n') | Char('N') => AppleiKeys::N,
        Char('m') | Char('M') => AppleiKeys::M,
        Char(',') => AppleiKeys::Comma,
        Char(';') => AppleiKeys::Semicolon,
        Char('?') => AppleiKeys::Question,

        Char('1') => AppleiKeys::Num1,
        Char('2') => AppleiKeys::Num2,
        Char('3') => AppleiKeys::Num3,
        Char('+') => AppleiKeys::NumPlus,

        LAlt => AppleiKeys::LShift, // Map Alt to Shift since "shift" actually does graphics characters.
        // TODO: Reverse
        Char('@') => AppleiKeys::At,
        Char('[') => AppleiKeys::LeftBracket,
        Char(']') => AppleiKeys::RightBracket,
        Char(' ') => AppleiKeys::Space,
        Char('<') => AppleiKeys::LessThan,
        Char('>') => AppleiKeys::GreaterThan,
        Interrupt => AppleiKeys::RunStop,
        RAlt => AppleiKeys::RShift,

        Char('0') => AppleiKeys::Num0,
        Char('.') => AppleiKeys::NumPeriod,
        Char('-') => AppleiKeys::NumMinus,
        Char('=') => AppleiKeys::NumEquals,

        _ => continue,
      })
    }

    mapped
  }
}

pub struct AppleiVirtualAdapter;

impl KeyAdapter<VirtualKey, AppleiKeys> for AppleiVirtualAdapter {
  fn map(state: &KeyState<VirtualKey>) -> KeyState<AppleiKeys> {
    let mut mapped = KeyState::new();

    for symbol in state.pressed() {
      /*if let VirtualKey::CommodoreApplei(symbol) = symbol {
      mapped.press(*symbol);
      }*/
    }

    mapped
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_positional() {
    let mut state = KeyState::<KeyPosition>::new();

    state.press(KeyPosition::A);
    state.press(KeyPosition::Apostrophe);
    state.press(KeyPosition::Digit9);
    state.press(KeyPosition::Semicolon);

    let mapped = AppleiKeyboardAdapter::map(&state);

    assert_eq!(
      vec![
        &AppleiKeys::A,
        &AppleiKeys::Apostrophe,
        &AppleiKeys::Num9,
        &AppleiKeys::Semicolon,
      ],
      mapped.pressed().collect::<Vec<_>>()
    );
  }

  #[test]
  fn test_symbolic() {
    let mut state = KeyState::<KeySymbol>::new();

    state.press(KeySymbol::Char('a'));
    state.press(KeySymbol::Char('\''));
    state.press(KeySymbol::Char('9'));

    let mapped = AppleiSymbolAdapter::map(&state);

    assert_eq!(
      vec![&AppleiKeys::A, &AppleiKeys::Apostrophe, &AppleiKeys::Num9,],
      mapped.pressed().collect::<Vec<_>>()
    );
  }

  #[test]
  fn test_symbolic_unshifting() {
    let mut state = KeyState::<KeySymbol>::new();

    state.press(KeySymbol::Char('"'));

    let mapped = AppleiSymbolAdapter::map(&state);

    assert_eq!(
      vec![&AppleiKeys::DoubleQuote],
      mapped.pressed().collect::<Vec<_>>()
    );
  }

  #[test]
  fn test_alt_to_shift() {
    let mut state = KeyState::<KeySymbol>::new();

    state.press(KeySymbol::LAlt);
    state.press(KeySymbol::Char('a'));

    let mapped = AppleiSymbolAdapter::map(&state);
    assert_eq!(
      vec![&AppleiKeys::LShift, &AppleiKeys::A],
      mapped.pressed().collect::<Vec<_>>()
    );

    state.release(KeySymbol::LAlt);
    state.press(KeySymbol::RAlt);

    let mapped = AppleiSymbolAdapter::map(&state);
    assert_eq!(
      vec![&AppleiKeys::A, &AppleiKeys::RShift],
      mapped.pressed().collect::<Vec<_>>()
    );
  }

  #[test]
  fn test_cursor_keys() {
    let mut state = KeyState::<KeySymbol>::new();

    state.press(KeySymbol::DownArrow);
    assert_eq!(
      vec![&AppleiKeys::CursorUpDown],
      AppleiSymbolAdapter::map(&state)
        .pressed()
        .collect::<Vec<_>>()
    );

    state.release(KeySymbol::DownArrow);
    state.press(KeySymbol::UpArrow);
    assert_eq!(
      vec![&AppleiKeys::LShift, &AppleiKeys::CursorUpDown],
      AppleiSymbolAdapter::map(&state)
        .pressed()
        .collect::<Vec<_>>()
    );

    state.press(KeySymbol::LeftArrow);
    assert_eq!(
      vec![
        &AppleiKeys::LShift,
        &AppleiKeys::CursorUpDown,
        &AppleiKeys::CursorLeftRight,
      ],
      AppleiSymbolAdapter::map(&state)
        .pressed()
        .collect::<Vec<_>>()
    );

    // map the up and left arrow, but give up on the right
    state.press(KeySymbol::RightArrow);
    assert_eq!(
      vec![
        &AppleiKeys::LShift,
        &AppleiKeys::CursorUpDown,
        &AppleiKeys::CursorLeftRight
      ],
      AppleiSymbolAdapter::map(&state)
        .pressed()
        .collect::<Vec<_>>()
    );
  }
}
