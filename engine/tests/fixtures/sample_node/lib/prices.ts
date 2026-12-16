export const TAX_RATE = 0.1;

export function applyDiscount(price: number, percent: number): number {
  return price - (price * percent) / 100;
}

export const formatPrice = (value: number): string => {
  return `$${value.toFixed(2)}`;
};
