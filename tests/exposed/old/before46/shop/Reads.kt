package shop

import org.jetbrains.exposed.sql.*
import org.jetbrains.exposed.sql.SqlExpressionBuilder.eq
import org.jetbrains.exposed.sql.SqlExpressionBuilder.plus
import org.jetbrains.exposed.sql.transactions.transaction

/** With `slice` and `select { }`, as it was until 0.46. */
class Reads {
    fun all() = transaction { Stock.selectAll().toList() }
    fun some() = transaction { Stock.slice(Stock.sku, Stock.name).selectAll().toList() }
    fun filtered() = transaction { Stock.select { Stock.sku eq "a" }.toList() }
    fun sliced() = transaction { Stock.slice(Stock.sku).select { Stock.amount eq 1 }.toList() }
    fun more(shelf: String?) = transaction {
        val query = Stock.slice(Stock.sku).selectAll()
        if (shelf != null) query.andWhere { Stock.shelf eq shelf }
        query.toList()
    }
    fun count() = transaction { Stock.select { Stock.amount eq 1 }.count() }
    fun nullsLast() = transaction { Stock.slice(Stock.sku).selectAll().orderBy(Stock.shelf, SortOrder.ASC_NULLS_LAST).toList() }
    fun plusText() = transaction { Stock.slice(Stock.name + "b").selectAll().toList() }
}
