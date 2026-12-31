package shop

import org.jetbrains.exposed.sql.*
import org.jetbrains.exposed.sql.SqlExpressionBuilder.eq
import org.jetbrains.exposed.sql.SqlExpressionBuilder.plus
import org.jetbrains.exposed.sql.transactions.transaction

/** As it is since 0.46. */
class Reads {
    fun all() = transaction { Stock.selectAll().toList() }
    fun some() = transaction { Stock.select(Stock.sku, Stock.name).toList() }
    fun filtered() = transaction { Stock.selectAll().where { Stock.sku eq "a" }.toList() }
    fun sliced() = transaction { Stock.select(Stock.sku).where { Stock.amount eq 1 }.toList() }
    fun more(shelf: String?) = transaction {
        val query = Stock.select(Stock.sku)
        if (shelf != null) query.andWhere { Stock.shelf eq shelf }
        query.toList()
    }
    fun count() = transaction { Stock.selectAll().where { Stock.amount eq 1 }.count() }
    fun nullsLast() = transaction { Stock.select(Stock.sku).orderBy(Stock.shelf, SortOrder.ASC_NULLS_LAST).toList() }
    fun plusText() = transaction { Stock.select(Stock.name + "b").toList() }
}
