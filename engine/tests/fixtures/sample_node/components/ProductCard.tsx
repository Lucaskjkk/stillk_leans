import React from "react";
import { applyDiscount, formatPrice } from "../lib/prices";

type Props = {
  name: string;
  price: number;
};

export function ProductCard({ name, price }: Props) {
  const discounted = applyDiscount(price, 10);
  return (
    <div className="card">
      <h2>{name}</h2>
      <p>{formatPrice(discounted)}</p>
    </div>
  );
}

export default ProductCard;
