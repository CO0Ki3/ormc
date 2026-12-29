package shop

import com.querydsl.core.BooleanBuilder
import com.querydsl.core.types.OrderSpecifier
import com.querydsl.core.types.dsl.BooleanExpression
import com.querydsl.core.types.dsl.StringPath
import com.querydsl.jpa.JPAExpressions
import com.querydsl.jpa.impl.JPAQueryFactory
import shop.QCustomer.customer
import shop.QOrder.order
import shop.QOrderLine.orderLine

fun hasStatus(status: OrderStatus?): BooleanExpression? = status?.let { order.status.eq(it) }

private fun StringPath.containsIfGiven(text: String?): BooleanExpression? =
    text?.takeIf { it.isNotBlank() }?.let { contains(it) }

/** The same kinds of queries as in `Search`, in the way of Kotlin. */
class KotlinSearch(private val queryFactory: JPAQueryFactory) {
    fun helpers(name: String?, status: OrderStatus?): List<Order> =
        queryFactory.selectFrom(order)
            .join(order.customer, customer).fetchJoin()
            .where(nameContains(name), hasStatus(status))
            .orderBy(order.id.desc())
            .fetch()

    private fun nameContains(name: String?): BooleanExpression? =
        if (name.isNullOrBlank()) null else customer.name.contains(name)

    fun extension(name: String?, email: String?): List<Customer> =
        queryFactory.selectFrom(customer)
            .where(customer.name.containsIfGiven(name), customer.email.containsIfGiven(email))
            .fetch()

    fun builder(email: String?, status: OrderStatus?): List<Order> {
        val where = BooleanBuilder().apply {
            email?.let { and(order.customer.email.eq(it)) }
            if (status != null) and(order.status.eq(status))
        }
        return queryFactory.selectFrom(order).where(where).fetch()
    }

    fun array(email: String?, after: Long?): List<Order> {
        val all = listOfNotNull(
            email?.let { order.customer.email.eq(it) },
            after?.let { order.id.gt(it) },
        ).toTypedArray()
        return queryFactory.selectFrom(order).where(*all).fetch()
    }

    fun byStatus(status: OrderStatus?): List<Order> =
        queryFactory.selectFrom(order)
            .where(
                when (status) {
                    null -> null
                    OrderStatus.PLACED, OrderStatus.PAID -> order.placedAt.isNotNull
                    OrderStatus.SHIPPED -> order.placedAt.isNull
                    else -> order.id.lt(0L)
                },
            )
            .orderBy(*sort(status))
            .fetch()

    private fun sort(status: OrderStatus?): Array<OrderSpecifier<*>> =
        if (status == OrderStatus.PAID) arrayOf(order.placedAt.desc(), order.id.asc())
        else arrayOf(order.id.asc())

    fun early(id: Long?): List<Order> {
        val known = id ?: return emptyList()
        return queryFactory.selectFrom(order).where(order.id.eq(known)).fetch()
    }

    fun infix(first: Long, second: Long): List<Order> =
        queryFactory.selectFrom(order).where((order.id eq first) or (order.id eq second)).fetch()

    private infix fun com.querydsl.core.types.dsl.NumberPath<Long>.eq(value: Long) = this.eq(value)

    private infix fun BooleanExpression.or(other: BooleanExpression) = this.or(other)

    fun receiver(least: Long): List<com.querydsl.core.Tuple> = with(orderLine) {
        queryFactory.select(sku, quantity.sum()).from(this)
            .groupBy(sku).having(quantity.sum().gt(least)).orderBy(quantity.sum().desc()).limit(10).fetch()
    }

    fun also(status: OrderStatus?, newest: Boolean): List<Order> =
        queryFactory.selectFrom(order)
            .also { if (status != null) it.where(order.status.eq(status)) }
            .apply { if (newest) orderBy(order.placedAt.desc()) }
            .fetch()

    fun subquery(sku: String?): List<Order> {
        val exists = sku?.run {
            JPAExpressions.selectOne().from(orderLine)
                .where(orderLine.order.eq(order), orderLine.sku.eq(this)).exists()
        }
        return queryFactory.selectFrom(order).where(exists).fetch()
    }

    fun cursor(after: Long?, size: Int): List<Order> {
        val query = queryFactory.selectFrom(order)
        after?.let { id -> query.where(order.id.lt(id)) }
        return query.orderBy(order.id.desc()).limit(size.toLong() + 1).fetch()
    }
}
