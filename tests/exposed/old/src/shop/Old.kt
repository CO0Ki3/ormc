package shop

import org.jetbrains.exposed.dao.IntEntity
import org.jetbrains.exposed.dao.IntEntityClass
import org.jetbrains.exposed.dao.id.EntityID
import org.jetbrains.exposed.dao.id.IntIdTable
import org.jetbrains.exposed.sql.*
import org.jetbrains.exposed.sql.SqlExpressionBuilder.concat
import org.jetbrains.exposed.sql.SqlExpressionBuilder.eq
import org.jetbrains.exposed.sql.SqlExpressionBuilder.plus
import org.jetbrains.exposed.sql.transactions.transaction

object Stock : Table("stock") {
    val sku = varchar("sku", 20)
    val name = varchar("name", 50).default("none")
    val amount = integer("amount").default(0)
    val shelf = varchar("shelf", 9).nullable()
    val checked = varchar("checked_by", 20).clientDefault { "nobody" }
    val zone = varchar("zone", 5).defaultExpression(stringLiteral("a"))
    override val primaryKey = PrimaryKey(sku)
}

object Boxes : IntIdTable("boxes") {
    val label = varchar("label", 50)
    val color = varchar("color", 20).default("brown")
    val note = varchar("note", 50).nullable()
}

class Box(id: EntityID<Int>) : IntEntity(id) {
    companion object : IntEntityClass<Box>(Boxes)

    var label by Boxes.label
    var color by Boxes.color
    var note by Boxes.note
}

/** What makes and changes rows. */
class Old {
    fun insert() = transaction { Stock.insert { it[sku] = "a" } }
    fun insertSome(shelf: String?) = transaction { Stock.insert { it[sku] = "a"; if (shelf != null) it[Stock.shelf] = shelf } }
    fun insertAll() = transaction { Stock.insert { it[amount] = 1; it[sku] = "a"; it[shelf] = null; it[name] = "b" } }
    fun insertId() = transaction { Boxes.insertAndGetId { it[label] = "a" } }
    fun insertIgnore() = transaction { Stock.insertIgnore { it[sku] = "a" } }
    fun batch(names: List<String>) = transaction { Stock.batchInsert(names) { this[Stock.sku] = it } }
    fun update() = transaction { Stock.update({ Stock.sku eq "a" }) { it[amount] = 2; it[shelf] = null } }
    fun delete() = transaction { Boxes.deleteAll() }
    fun new() = transaction { Box.new { label = "a" } }
    fun newWithNote() = transaction { Box.new { note = "b"; label = "a" } }
    fun change() = transaction { Box.findById(1)?.note = "c" }
}
