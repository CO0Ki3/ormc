package shop

import com.querydsl.jpa.impl.JPAQueryFactory
import shop.QOrder.order

class Search(private val query: JPAQueryFactory) {
    fun page(filter: Filter, page: Int): List<OrderRow> =
        query
            .select(Projections.constructor(OrderRow::class.java, order.id, order.customer.email))
            .from(order)
            .where(
                filter.email?.let { order.customer.email.startsWith(it) },
                order.status.eq(OrderStatus.PAID).takeIf { filter.paidOnly },
            )
            .limit(20)
            .offset(page * 20L)
            .fetch()
}

data class Filter(val email: String?, val paidOnly: Boolean)

data class OrderRow(val id: Long, val email: String)
