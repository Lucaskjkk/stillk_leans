export type WidgetState = { label: string };

export function describeWidget(state: WidgetState): { text: string } {
  return { text: `Widget:${state.label}` };
}

export class Counter {
  private value = 0;

  constructor(start = 0) {
    this.value = start;
  }

  async load(seed: number) {
    this.value = seed;
  }

  render() {
    return `count=${this.value}`;
  }
}

export const identity = <T>(value: T): T => value;

export * from "./prices";
