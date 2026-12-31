package shop

import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.dao.id.*
import org.jetbrains.exposed.v1.dao.*
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Customers : IntIdTable("customers") {
    val email = varchar("email", 100)
}

object Orders : IntIdTable("orders") {
    val buyer = reference("buyer_id", Customers)
    val status = varchar("status", 20).default("new")
    val total = decimal("total", 10, 2)
}

class Customer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Customer>(Customers)

    var email by Customers.email
}

class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)

    var status by Orders.status
    var buyer by Customer referencedOn Orders.buyer
}

/** A condition that is put together. */
fun find(email: String?, status: String?) = transaction {
    val query = (Orders innerJoin Customers).select(Orders.id, Orders.total)
    if (email != null) query.andWhere { Customers.email eq email }
    if (status != null) query.andWhere { Orders.status eq status }
    query.orderBy(Orders.total to SortOrder.DESC).limit(20).toList()
}

/** One more query for each customer, and an `UPDATE` that nobody calls for. */
fun remind() = transaction {
    for (order in Order.find { Orders.status eq "open" }) {
        mail(order.buyer.email)
        order.status = "reminded"
    }
}
