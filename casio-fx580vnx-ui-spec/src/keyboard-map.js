/**
 * Physical keyboard -> Casio fx-580VN X key_id mapping.
 * Keeps all 50 physical keys reachable via mouse, touch, or desktop keyboard.
 */
export const KEYBOARD_TO_CASIO_KEY = {
  "0": "KEY_0",
  "1": "KEY_1",
  "2": "KEY_2",
  "3": "KEY_3",
  "4": "KEY_4",
  "5": "KEY_5",
  "6": "KEY_6",
  "7": "KEY_7",
  "8": "KEY_8",
  "9": "KEY_9",
  ".": "KEY_DOT",
  ",": "KEY_DOT",
  "+": "KEY_PLUS",
  "-": "KEY_MINUS",
  "*": "KEY_MUL",
  "x": "KEY_X",
  "/": "KEY_DIV",
  "(": "KEY_LPAREN",
  ")": "KEY_RPAREN",
  "^": "KEY_POW",
  "Enter": "KEY_EQ",
  "=": "KEY_EQ",
  "Backspace": "KEY_DEL",
  "Delete": "KEY_DEL",
  "Escape": "KEY_AC",
  "ArrowUp": "KEY_UP",
  "ArrowDown": "KEY_DOWN",
  "ArrowLeft": "KEY_LEFT",
  "ArrowRight": "KEY_RIGHT",
  "m": "KEY_MENU",
  "M": "KEY_MENU",
  "s": "KEY_SIN",
  "c": "KEY_COS",
  "t": "KEY_TAN",
  "r": "KEY_SQRT",
  "f": "KEY_FRAC",
  "d": "KEY_SD",
  "e": "KEY_EXP",
  "a": "KEY_ANS",
  "o": "KEY_OPTN",
};

export function mapKeyboardEventToKeyId(event) {
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  if (event.key === "Shift") return null;
  return KEYBOARD_TO_CASIO_KEY[event.key] ?? null;
}
