"""Sample Django-like models for analyzer tests (parsed only, never imported)."""


class Model:  # noqa: D101 — stand-in so AST sees models.Model-like bases without Django
    pass


class models:  # noqa: N801
    Model = Model

    class CharField:
        def __init__(self, *args, **kwargs):
            pass

    class DecimalField:
        def __init__(self, *args, **kwargs):
            pass

    class IntegerField:
        def __init__(self, *args, **kwargs):
            pass

    class ForeignKey:
        def __init__(self, *args, **kwargs):
            pass

    CASCADE = "CASCADE"


class Product(models.Model):
    """Catalog product."""

    name = models.CharField(max_length=120)
    preco = models.DecimalField(max_digits=10, decimal_places=2)

    def apply_discount(self, percent: float) -> float:
        return float(self.preco) * (1 - percent / 100)


class Order(models.Model):
    product = models.ForeignKey(Product, on_delete=models.CASCADE)
    quantity = models.IntegerField(default=1)
