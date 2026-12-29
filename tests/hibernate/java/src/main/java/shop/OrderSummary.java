package shop;

/** What a query reads of an order. */
public record OrderSummary(Long id, OrderStatus status) {}
