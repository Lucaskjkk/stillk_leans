import { ProductCard } from "../components/ProductCard";
import { TAX_RATE } from "../lib/prices";

export default function HomePage() {
  return (
    <main>
      <ProductCard name="Widget" price={100 * (1 + TAX_RATE)} />
    </main>
  );
}
