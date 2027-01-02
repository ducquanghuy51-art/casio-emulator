export type CalcMode =
  | "Calculate"
  | "Complex"
  | "Base-N"
  | "Matrix"
  | "Vector"
  | "Statistics"
  | "Distribution"
  | "Table"
  | "Equation"
  | "Inequality"
  | "Verify"
  | "Ratio";

export type KeyId = string;

export interface SetupConfig {
  input_output?: "MathI/MathO" | "MathI/DecimalO" | "LineI/LineO" | "LineI/DecimalO";
  io_format?: "MathI/MathO" | "MathI/DecimalO" | "LineI/LineO" | "LineI/DecimalO";
  angle_unit?: "Deg" | "Rad" | "Gra";
  number_format?: "Norm 1" | "Norm 2" | string;
  fraction_result?: "ab/c" | "d/c";
  complex_format?: "a+bi" | "r∠θ";
  stat_frequency?: "On" | "Off";
  table_mode?: "f(x)" | "f(x),g(x)";
  decimal_mark?: "Dot" | "Comma";
  digit_separator?: "On" | "Off";
  engineer_symbol?: "On" | "Off";
  recurring_decimal?: "On" | "Off";
  eqn_complex_roots?: "On" | "Off";
  language?: "English" | "Vietnamese";
  [key: string]: unknown;
}

export interface ScrollFlags {
  up: boolean;
  down: boolean;
  left: boolean;
  right: boolean;
}

export interface VirtualDisplayFrame {
  status: "ok" | "error";
  mode?: CalcMode;
  modeCode?: string;
  screen?: string;
  inputLine?: string;
  outputLines?: string[];
  cursorIndex?: number;
  overwrite?: boolean;
  lineNearlyFull?: boolean;
  showingResult?: boolean;
  angleUnit?: "Degree" | "Radian" | "Gradian";
  ioFormat?: "MathI/MathO" | "MathI/DecimalO" | "LineI/LineO" | "LineI/DecimalO";
  baseNRadix?: "DEC" | "HEX" | "BIN" | "OCT";
  /** LCD darkness: -1 lightest, 0 default, 1 darkest. */
  contrast?: number;
  scroll?: ScrollFlags;
  display?: string;
  decimal?: number;
  screens?: string[];
  errorCode?: string;
  detail?: string;
  indicators?: string[];
}

export interface EvalResult {
  status: "ok" | "error";
  display?: string;
  decimal?: number;
  errorCode?: string;
  detail?: string;
  [key: string]: unknown;
}

export interface ConformanceTestCase {
  id: string;
  mode?: CalcMode;
  setup?: SetupConfig;
  memoryInit?: Record<string, string | number>;
  input: Record<string, unknown>;
  expected?: Record<string, unknown>;
}

export type ConformanceActualResult = Record<string, unknown>;

export interface CreateOptions {
  worker?: boolean;
  wasmUrl?: string | URL;
  workerUrl?: string | URL;
  wasmBytes?: BufferSource;
  wasmModule?: WebAssembly.Module;
}

export class WasmCasioInstance {
  dispatchRaw(reqJsonString: string): string;
  dispatch(payload: Record<string, unknown>): Record<string, unknown>;
  resetAll(): void;
  applySetup(setup: Partial<SetupConfig>): Record<string, unknown>;
  setMode(mode: CalcMode): Record<string, unknown>;
  getState(): Record<string, unknown>;
  getFrame(): VirtualDisplayFrame;
  pressKey(keyId: KeyId): VirtualDisplayFrame;
  pressKeyCode(code: number): VirtualDisplayFrame;
  pressSequence(keyIds: KeyId[]): VirtualDisplayFrame;
  evaluateExpression(expr: string): EvalResult;
  executeConformance(testCase: ConformanceTestCase): ConformanceActualResult;
  dispose(): void;
}

export class CasioWorkerClient {
  static create(options?: CreateOptions): Promise<CasioWorkerClient>;
  resetAll(): Promise<void>;
  applySetup(setup: Partial<SetupConfig>): Promise<Record<string, unknown>>;
  setMode(mode: CalcMode): Promise<Record<string, unknown>>;
  getState(): Promise<Record<string, unknown>>;
  getFrame(): Promise<VirtualDisplayFrame>;
  pressKey(keyId: KeyId): Promise<VirtualDisplayFrame>;
  pressKeyCode(code: number): Promise<VirtualDisplayFrame>;
  pressSequence(keyIds: KeyId[]): Promise<VirtualDisplayFrame>;
  evaluateExpression(expr: string): Promise<EvalResult>;
  executeConformance(testCase: ConformanceTestCase): Promise<ConformanceActualResult>;
  dispatch(payload: Record<string, unknown>): Promise<Record<string, unknown>>;
  dispose(): void;
}

export class CasioEmulator {
  static create(options?: CreateOptions & { worker?: false }): Promise<WasmCasioInstance>;
  static create(options: CreateOptions & { worker: true }): Promise<CasioWorkerClient>;
}

export default CasioEmulator;
