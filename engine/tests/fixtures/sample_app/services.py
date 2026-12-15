"""Sample services referencing Product.preco."""

from sample_app.models import Product


def price_report(product: Product) -> dict[str, float]:
    """Build a simple price report using Product.preco."""
    discounted = product.apply_discount(10)
    return {"preco": float(product.preco), "discounted": discounted}
