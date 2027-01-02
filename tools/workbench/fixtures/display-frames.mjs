/**
 * 8 Canonical DisplayFrame Fixtures for Isolated LCD Plugin Development & Gate P3 Testing (DES-004).
 * Zero Backend and zero Faceplate required!
 */

export const DISPLAY_FRAME_FIXTURES = Object.freeze([
  {
    id: "calc-idle",
    label: "1. Calculate Idle (√□✎ [D])",
    frame: {
      screen: "NormalInput",
      mode: "Calculate",
      modeCode: "1",
      inputLine: "",
      cursorIndex: 0,
      overwrite: false,
      showingResult: false,
      display: "0",
      outputLines: [],
      indicators: ["IND_MATH", "IND_DEG"],
    },
  },
  {
    id: "calc-result",
    label: "2. Calculate Result (Fraction)",
    frame: {
      screen: "NormalInput",
      mode: "Calculate",
      modeCode: "1",
      inputLine: "sin(30)+1/4",
      cursorIndex: 11,
      overwrite: false,
      showingResult: true,
      display: "3/4",
      outputLines: ["3/4"],
      indicators: ["IND_MATH", "IND_DEG"],
    },
  },
  {
    id: "calc-editing",
    label: "3. Editing + SHIFT + MEM",
    frame: {
      screen: "NormalInput",
      mode: "Calculate",
      modeCode: "1",
      inputLine: "√(2)+3×5",
      cursorIndex: 5,
      overwrite: false,
      showingResult: false,
      display: "",
      outputLines: [],
      indicators: ["IND_SHIFT", "IND_MEM", "IND_MATH", "IND_DEG"],
    },
  },
  {
    id: "main-menu",
    label: "4. MainMenu (8:Table)",
    frame: {
      screen: "MainMenu",
      mode: "Table",
      modeCode: "8",
      inputLine: "8:Table",
      selectedIndex: 7,
      display: null,
      outputLines: [],
      indicators: ["IND_MATH", "IND_DEG"],
    },
  },
  {
    id: "setup-menu",
    label: "5. SETUP Menu (Page 1)",
    frame: {
      screen: "SetupMenu",
      mode: "SETUP",
      modeCode: "1",
      inputLine: "SETUP (1/4)",
      display: null,
      outputLines: [
        "1:Input/Output (MathI/MathO)",
        "2:Angle Unit (Degree)",
        "3:Number Format (Norm 1)",
        "4:Engineer Symbol (Off)",
      ],
      indicators: ["IND_MATH", "IND_DEG"],
      scroll: { up: false, down: true },
      view: {
        kind: "list",
        rows: [["1:Input/Output"], ["2:Angle Unit"], ["3:Number Format"], ["4:Engineer Symbol"]],
        columns: 1,
        page: 0,
        pages: 4,
      },
    },
  },
  {
    id: "error-screen",
    label: "6. ErrorScreen (Math ERROR)",
    frame: {
      screen: "ErrorScreen",
      mode: "Calculate",
      modeCode: "1",
      inputLine: "1÷0",
      errorCode: "Math ERROR",
      display: "Math ERROR",
      error: { code: "Math ERROR", actions: ["[AC] :Cancel", "[◀][▶]:Goto"] },
      outputLines: [],
      indicators: ["IND_MATH", "IND_DEG"],
    },
  },
  {
    id: "matrix-edit",
    label: "7. Matrix 3×3 (MatA)",
    frame: {
      screen: "MatrixEdit",
      mode: "Matrix",
      modeCode: "4",
      inputLine: "MatA (3×3)",
      display: null,
      outputLines: [
        "[ 1   2   3 ]",
        "[ 0   4   5 ]",
        "[ 1   0   6 ]",
        "Row 1 Col 1 = 1",
      ],
      indicators: ["IND_MATH", "IND_DEG"],
      view: {
        kind: "matrix", title: "MatA=", value: "1", cells: [["1", "2", "3"], ["0", "4", "5"], ["1", "0", "6"]], row: 0, col: 0,
      },
    },
  },
  {
    id: "complex-result",
    label: "8. Complex Mode (1+i)²",
    frame: {
      screen: "NormalInput",
      mode: "Complex",
      modeCode: "2",
      inputLine: "(1+i)²",
      cursorIndex: 6,
      showingResult: true,
      display: "2i",
      outputLines: ["2i"],
      indicators: ["IND_MATH", "IND_DEG", "IND_COMPLEX_RECT"],
    },
  },
]);

export function getFixtureById(id) {
  return DISPLAY_FRAME_FIXTURES.find((f) => f.id === id) || DISPLAY_FRAME_FIXTURES[0];
}
