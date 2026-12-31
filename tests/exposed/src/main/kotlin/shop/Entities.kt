package shop

import java.util.UUID
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.dao.id.EntityID
import org.jetbrains.exposed.v1.dao.*
import org.jetbrains.exposed.v1.dao.java.UUIDEntity
import org.jetbrains.exposed.v1.dao.java.UUIDEntityClass
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

class Customer(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Customer>(Customers)
    var name by Customers.name
    var email by Customers.email
    var city by Customers.city
    val orders by Order referrersOn Orders.buyer
    val coupons by Coupon optionalReferrersOn Coupons.owner
}

class Order(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Order>(Orders)
    var status by Orders.status
    var note by Orders.note
    var total by Orders.total
    var isOpen by Orders.isOpen
    var placedAt by Orders.placedAt
    var buyer by Customer referencedOn Orders.buyer
    var tags by Tag via OrderTags
    val reviews by Review optionalReferrersOn ReviewsTable.order orderBy ReviewsTable.stars
    fun close() { isOpen = false }
}

class Tag(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Tag>(Tags)
    var label by Tags.label
}

class Review(id: EntityID<Long>) : LongEntity(id) {
    companion object : LongEntityClass<Review>(ReviewsTable)
    var text by ReviewsTable.text
    var stars by ReviewsTable.stars
    var order by Order optionalReferencedOn ReviewsTable.order
}

class Coupon(id: EntityID<UUID>) : UUIDEntity(id) {
    companion object : UUIDEntityClass<Coupon>(Coupons)
    var label by Coupons.label
    var percent by Coupons.percent
    var owner by Customer optionalReferencedOn Coupons.owner
}

class Country(id: EntityID<String>) : Entity<String>(id) {
    companion object : EntityClass<String, Country>(Countries)
    var title by Countries.title
}

/** Reads and writes with objects. */
class Entities {
    fun findById(id: Int) = transaction { Order.findById(id) }
    fun get(id: Int) = transaction { runCatching { Order[id] } }
    fun all() = transaction { Order.all().toList() }
    fun find() = transaction { Order.find { Orders.status eq Status.NEW }.toList() }
    fun findOp() = transaction { Order.find(Orders.isOpen eq true).toList() }
    fun findOrdered() = transaction { Order.find { Orders.isOpen eq true }.orderBy(Orders.placedAt to SortOrder.DESC).limit(5).toList() }
    fun findPage() = transaction { Order.all().limit(5).offset(10).map { it.id.value } }
    fun findCount() = transaction { Order.find { Orders.isOpen eq true }.count() }
    fun findEmpty() = transaction { Order.find { Orders.isOpen eq true }.empty() }
    fun findFirst() = transaction { Order.find { Orders.isOpen eq true }.firstOrNull() }
    fun findLocked() = transaction { Order.find { Orders.isOpen eq true }.forUpdate().toList() }
    fun allCount() = transaction { Order.all().count() }
    fun count() = transaction { Order.count() }
    fun countSome() = transaction { Order.count(Orders.isOpen eq true) }
    fun forIds(ids: List<Int>) = transaction { Order.forIds(ids).toList() }
    fun new(name: String) = transaction { Customer.new { this.name = name } }
    fun newTwo(name: String, email: String?) = transaction { Customer.new { this.name = name; this.email = email; city = "a" }.id.value }
    fun newSome(name: String, email: String?) = transaction { Customer.new { this.name = name; if (email != null) this.email = email } }
    fun newAfterQuery(name: String) = transaction {
        Customer.new {
            this.name = name
            if (Customer.find { Customers.name eq name }.empty()) city = "a"
            email = "b"
        }
    }
    fun newAfterFlush(name: String) = transaction {
        val first = Customer.new { this.name = name }
        Customer.new {
            this.name = name
            city = if (Customer.find { Customers.name eq name }.empty()) first.name else "a"
        }
        first.city = "b"
    }
    fun newWithId() = transaction { Customer.new(5) { name = "a" } }
    fun newWithDefaults() = transaction { val own = Customer.new { name = "a" }; Order.new { this.buyer = own; total = 1.toBigDecimal() } }
    fun newUuid(label: String) = transaction { Coupon.new { this.label = label } }
    fun newText(iso: String) = transaction { Country.new(iso) { title = "a" } }
    fun newThree(names: List<String>) = transaction { names.forEach { n -> Tag.new { label = n } } }
    fun change(id: Int) = transaction { val order = Order.findById(id); order?.note = "a" }
    fun changeTwo(id: Int) = transaction { Order.findById(id)?.apply { note = "a"; isOpen = false } }
    fun changeSome(id: Int, note: String?, isOpen: Boolean) = transaction {
        val order = Order.findById(id) ?: return@transaction
        if (note != null) order.note = note
        if (isOpen) order.isOpen = false
    }
    fun changeByMethod(id: Int) = transaction { Order.findById(id)?.close() }
    fun changeThenRead(id: Int) = transaction {
        val order = Order.findById(id) ?: return@transaction
        order.note = "a"
        Order.find { Orders.isOpen eq true }.toList()
        order.note = "b"
    }
    fun changeAll() = transaction { Order.find { Orders.isOpen eq false }.forEach { it.note = "a" } }
    fun changeAndFlush(id: Int) = transaction { Order.findById(id)?.let { it.note = "a"; it.flush() } }
    fun changeReference(id: Int, buyer: Int) = transaction { val customer = Customer.findById(buyer) ?: return@transaction; Order.findById(id)?.buyer = customer }
    fun findByIdAndUpdate(id: Int) = transaction { Order.findByIdAndUpdate(id) { it.note = "a" } }
    fun delete(id: Int) = transaction { Order.findById(id)?.delete() }
    fun deleteAll() = transaction { Order.find { Orders.isOpen eq false }.forEach { it.delete() } }
    fun deleteNew() = transaction { Tag.new { label = "a" }.delete() }
    fun reference(id: Int) = transaction { Order.findById(id)?.buyer?.name }
    fun referenceId(id: Int) = transaction { Order.findById(id)?.readValues?.get(Orders.buyer) }
    fun optionalReference(code: UUID) = transaction { Coupon.findById(code)?.owner?.name }
    fun referenceInLoop() = transaction { Order.all().map { it.buyer.name } }
    fun referrers(id: Int) = transaction { Customer.findById(id)?.orders?.toList() }
    fun referrersCount(id: Int) = transaction { Customer.findById(id)?.orders?.count() }
    fun referrersInLoop() = transaction { Customer.all().map { c -> c.orders.map { it.id.value } } }
    fun referrersOrdered(id: Int) = transaction { Order.findById(id)?.reviews?.toList() }
    fun optionalReferrers(id: Int) = transaction { Customer.findById(id)?.coupons?.toList() }
    fun via(id: Int) = transaction { Order.findById(id)?.tags?.toList() }
    fun setVia(id: Int) = transaction { val tag = Tag.new { label = "a" }; Order.findById(id)?.tags = SizedCollection(listOf(tag)) }
    fun with() = transaction { Order.all().with(Order::buyer).map { it.buyer.name } }
    fun withMany() = transaction { Customer.all().with(Customer::orders).map { it.orders.count() } }
    fun withTwo() = transaction { Order.all().with(Order::buyer, Order::reviews).toList() }
    fun withVia() = transaction { Order.all().with(Order::tags).toList() }
    fun withNested() = transaction { Customer.all().with(Customer::orders, Order::tags).toList() }
    fun load(id: Int) = transaction { Order.findById(id)?.load(Order::buyer) }
    fun wrapRows() = transaction { Order.wrapRows((Orders innerJoin Customers).selectAll().where { Customers.city eq "a" }).toList() }
    fun wrapRowsSelected() = transaction { Order.wrapRows((Orders innerJoin Customers).select(Orders.columns)).map { it.note } }
    fun refresh(id: Int) = transaction { Order.findById(id)?.refresh() }
    fun textId(iso: String) = transaction { Country.findById(iso)?.title }
    fun dslAndDao(id: Int) = transaction { Order.findById(id)?.note = "a"; Customers.update({ Customers.id eq 1 }) { it[city] = "b" } }
}
