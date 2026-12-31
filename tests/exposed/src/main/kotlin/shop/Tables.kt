package shop

import org.jetbrains.exposed.v1.core.ReferenceOption
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.dao.id.CompositeIdTable
import org.jetbrains.exposed.v1.core.dao.id.IdTable
import org.jetbrains.exposed.v1.core.dao.id.IntIdTable
import org.jetbrains.exposed.v1.core.dao.id.LongIdTable
import org.jetbrains.exposed.v1.core.dao.id.java.UUIDTable
import org.jetbrains.exposed.v1.core.java.javaUUID
import org.jetbrains.exposed.v1.javatime.CurrentDateTime
import org.jetbrains.exposed.v1.javatime.date
import org.jetbrains.exposed.v1.javatime.datetime

enum class Status { NEW, PAID, SENT }

object Customers : IntIdTable("customers") {
    val name = varchar("name", 50)
    val email = varchar("email", 100).nullable()
    val city = varchar("city", 50).nullable()
}

object Orders : IntIdTable("orders") {
    val status = enumerationByName("status", 20, Status::class).default(Status.NEW)
    val note = text("note").nullable()
    val buyer = reference("buyer_id", Customers, onDelete = ReferenceOption.CASCADE)
    val total = decimal("total", 10, 2)
    val isOpen = bool("is_open").default(true)
    val placedAt = datetime("placed_at").defaultExpression(CurrentDateTime)
}

object OrderLines : Table("order_lines") {
    val order = reference("order_id", Orders)
    val sku = varchar("sku", 20)
    val quantity = integer("quantity").default(1)
    val price = decimal("price", 10, 2)
    override val primaryKey = PrimaryKey(order, sku)
}

/** Without an id. */
object Stock : Table("stock") {
    val sku = varchar("sku", 20)
    val amount = integer("amount")
    val shelf = integer("shelf").nullable()
    override val primaryKey = PrimaryKey(sku)
}

object Coupons : UUIDTable("coupons", "code") {
    val label = varchar("label", 30)
    val percent = integer("percent").clientDefault { 10 }
    val owner = optReference("owner_id", Customers)
    val day = date("day").nullable()
}

/** The name is the one of the object, without `Table` at its end. */
object ReviewsTable : LongIdTable() {
    val text = text("text")
    val stars = integer("stars")
    val order = optReference("order_id", Orders)
    val parent = reference("parent_id", ReviewsTable).nullable()
}

/** An id that the program gives. */
object Countries : IdTable<String>("countries") {
    override val id = varchar("iso", 2).entityId()
    val title = varchar("title", 50).uniqueIndex()
    override val primaryKey = PrimaryKey(id)
}

object Shelves : CompositeIdTable("shelves") {
    val hall = integer("hall").entityId()
    val place = integer("place").entityId()
    val label = varchar("label", 20)
    override val primaryKey = PrimaryKey(hall, place)
}

/** Names that need quotes, or have a schema. */
object Names : Table("depot.Boxes") {
    val order = integer("order")
    val userName = varchar("userName", 20)
    val upper = integer("UPPER_ID")
    val comment = varchar("comment", 20)
    val version = integer("version")
    val limit = integer("limit")
    val dashed = integer("first-one")
}

object Reserved : Table("user") {
    val id = integer("id").autoIncrement()
    val group = varchar("group", 20)
    override val primaryKey = PrimaryKey(id)
}

object MixedCase : Table("BoxLabels") {
    val id = integer("id")
    val labelText = varchar("labelText", 20)
}

object OrderTags : Table("order_tags") {
    val order = reference("order_id", Orders)
    val tag = reference("tag_id", Tags)
    override val primaryKey = PrimaryKey(order, tag)
}

object Tags : IntIdTable("tags") {
    val label = varchar("label", 20)
}

object Receipts : Table("receipts") {
    val number = long("number").autoIncrement("receipt_numbers")
    val key = javaUUID("receipt_id").autoGenerate()
    val order = integer("order_id").references(Orders.id)
    override val primaryKey = PrimaryKey(number)
}
