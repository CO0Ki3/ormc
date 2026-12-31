package shop

import kotlinx.coroutines.runBlocking
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementType
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.TransactionManager
import org.jetbrains.exposed.v1.jdbc.transactions.suspendTransaction
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

/** What stands around the statements, and SQL as text. */
class Flows {
    private suspend fun <T> dbQuery(block: suspend () -> T): T = suspendTransaction { block() }
    private fun <T> read(block: () -> T): T = transaction { block() }

    fun wrapped(id: Int) = read { Orders.select(Orders.id).where { Orders.id eq id }.toList() }
    fun suspended(id: Int) = runBlocking { dbQuery { Orders.select(Orders.id).where { Orders.id eq id }.toList() } }
    fun nested(id: Int) = transaction {
        transaction { Orders.update({ Orders.id eq id }) { it[isOpen] = false } }
        Orders.select(Orders.isOpen).where { Orders.id eq id }.toList()
    }
    fun early(id: Int?) = transaction {
        if (id == null) return@transaction 0
        Orders.deleteWhere { Orders.id eq id }
    }
    fun leaves(id: Int?): Int = transaction {
        val own = id ?: return@transaction 0
        Orders.deleteWhere { Orders.id eq own }
    }
    fun outside(id: Int): Int {
        val query = transaction { Orders.select(Orders.id).where { Orders.id eq id } }
        return transaction { query.toList().size }
    }
    fun exec() = transaction { exec("SELECT 1") { it.next() } }
    fun execUpdate() = transaction { exec("UPDATE orders SET note = NULL") }
    fun execArgs(id: Int) = transaction { exec("DELETE FROM orders WHERE id = ?", listOf(IntegerColumnType() to id)) }
    fun execArgsAndType(id: Int) = transaction { exec("SELECT note FROM orders WHERE id = ?", listOf(IntegerColumnType() to id), StatementType.SELECT) { rows -> rows.next() } }
    fun execText(own: Boolean) = transaction {
        val table = if (own) "orders" else "customers"
        exec("ANALYZE $table")
    }
    fun execManager() = transaction { TransactionManager.current().exec("DELETE FROM orders") }
    fun execTrimmed() = transaction {
        exec(
            """
            SELECT id
            FROM orders
            """.trimIndent(),
        ) { it.next() }
    }
    fun execMargin() = transaction {
        exec(
            """
            |SELECT id
            |FROM orders
            """.trimMargin(),
        ) { it.next() }
    }
    fun execMarginOf(own: Boolean) = transaction {
        val table = if (own) "orders" else "customers"
        exec(
            """
            |DELETE FROM $table
            |WHERE id = 1 | 2
            """.trimMargin(),
        )
    }
    fun execEmpty() = transaction { exec("") }
    fun execMany() = transaction { execInBatch(listOf("DELETE FROM orders", "DELETE FROM customers")) }
    fun resultDecides(id: Int) = transaction {
        val row = Orders.select(Orders.status).where { Orders.id eq id }.firstOrNull() ?: return@transaction
        if (row[Orders.status] == Status.NEW) Orders.deleteWhere { Orders.id eq id }
    }
    fun countDecides(id: Int) = transaction { if (Orders.update({ Orders.id eq id }) { it[isOpen] = false } == 0) Orders.insert { it[buyer] = 1; it[total] = 1.toBigDecimal() } }
    fun twoResults(a: String, b: String) = transaction {
        if (customer(a) == null) return@transaction
        if (customer(b) == null) Customers.insert { it[name] = b }
    }
    private fun customer(name: String) = Customers.select(Customers.id).where { Customers.name eq name }.singleOrNull()
    fun rowsInLoop() = transaction { Orders.select(Orders.id).forEach { row -> OrderLines.selectAll().where { OrderLines.order eq row[Orders.id] }.toList() } }
}
