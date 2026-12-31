package shop

import java.io.File
import java.lang.reflect.InvocationHandler
import java.lang.reflect.Method
import java.lang.reflect.Proxy
import java.math.BigDecimal
import java.sql.Connection
import java.sql.DatabaseMetaData
import java.sql.PreparedStatement
import java.sql.ResultSet
import java.sql.ResultSetMetaData
import java.sql.SQLException
import java.sql.Timestamp
import java.time.LocalDateTime
import java.util.UUID

/**
 * A database that only says which one it is, as the real drivers do. It writes down every statement,
 * and answers with as many rows as it is told.
 */
class Driver(private val database: String) {
    val sent = mutableListOf<String>()

    /** How many rows each query finds. The last number is for all that follow. */
    private var rows = listOf(0)
    private var count = 0

    fun start(rows: List<Int>) {
        sent.clear()
        this.rows = rows
        count = 0
    }

    private fun next() = rows[minOf(count++, rows.size - 1)]

    /** What the driver says of a server: PostgreSQL 17 and MySQL 8.4 with names as on Linux. */
    private val isMySql = database == "mysql"
    private val keywords = File("../../src/exposed/keywords.$database.txt").readText().split(Regex("\\s+")).filter { it.isNotEmpty() }

    fun connection(): Connection = fake { method, args ->
        when (method.name) {
            "getMetaData" -> metadata()
            "prepareStatement" -> statement(args[0] as String)
            "createStatement" -> statement(null)
            "getCatalog", "getSchema" -> "shop"
            "getTransactionIsolation" -> Connection.TRANSACTION_READ_COMMITTED
            else -> nothing(method)
        }
    }

    private fun metadata(): DatabaseMetaData = fake { method, _ ->
        when (method.name) {
            "getDriverName" -> if (isMySql) "MySQL Connector/J" else "PostgreSQL JDBC Driver"
            "getDatabaseProductName" -> if (isMySql) "MySQL" else "PostgreSQL"
            "getDatabaseProductVersion" -> if (isMySql) "8.4.0" else "17.0"
            "getDatabaseMajorVersion" -> if (isMySql) 8 else 17
            "getDatabaseMinorVersion" -> if (isMySql) 4 else 0
            "getURL" -> "jdbc:$database://shop/shop"
            "getIdentifierQuoteString" -> if (isMySql) "`" else "\""
            "getExtraNameCharacters" -> if (isMySql) "$" else ""
            "getSQLKeywords" -> keywords.joinToString(",")
            "getMaxColumnNameLength" -> if (isMySql) 64 else 63
            "storesUpperCaseQuotedIdentifiers" -> isMySql
            "storesLowerCaseIdentifiers" -> !isMySql
            "supportsMixedCaseIdentifiers" -> isMySql
            "supportsMixedCaseQuotedIdentifiers" -> true
            "supportsMultipleResultSets", "supportsSelectForUpdate" -> true
            "getDefaultTransactionIsolation" -> Connection.TRANSACTION_READ_COMMITTED
            else -> nothing(method)
        }
    }

    private fun statement(text: String?): PreparedStatement {
        var batch = 0
        var last = text
        return fake { method, args ->
            if (method.name == "addBatch") {
                batch++
                if (args.isNotEmpty()) write(args[0] as String)
            }
            if (method.name.startsWith("execute")) {
                last = args.firstOrNull() as? String ?: text
                last?.let { write(it) }
            }
            when (method.name) {
                "executeQuery" -> result(last!!, next())
                // An insert always works, and an update finds what a query would.
                "executeUpdate" -> if (last!!.startsWith("INSERT")) 1 else minOf(rows.last(), 1)
                "execute" -> false
                "executeBatch" -> IntArray(batch) { 1 }
                "getGeneratedKeys", "getResultSet" -> result(last!!, maxOf(batch, 1))
                "getUpdateCount" -> -1
                else -> nothing(method)
            }
        }
    }

    private fun write(sql: String) {
        sent += sql.replace(Regex("\\s+"), " ").trim()
    }

    /** Every row has the same values, by the names of the columns. A count is always 1. */
    private fun result(sql: String, count: Int): ResultSet {
        val columns = if (sql.startsWith("SELECT", true)) selected(sql) else emptyList()
        val is_count = columns.size == 1 && columns[0].startsWith("COUNT(", true)
        var row = 0
        return fake { method, args ->
            when (method.name) {
                "next" -> ++row <= if (is_count) 1 else count
                "getMetaData" -> fake<ResultSetMetaData> { own, _ -> if (own.name == "getColumnCount") 1 else "plan" }
                "findColumn" -> KEYS.indexOf(args[0]).let { if (it < 0) throw SQLException("no ${args[0]}") else it + 1 }
                "getObject", "getString", "getInt", "getLong", "getTimestamp", "getBytes" -> {
                    val name = when (val at = args[0]) {
                        is String -> at
                        else -> columns.getOrNull(at as Int - 1) ?: KEYS.getOrElse(at - 1) { "id" }
                    }
                    val value = value(name, sql, row)
                    when (method.name) {
                        "getInt" -> (value as Number).toInt()
                        "getLong" -> (value as Number).toLong()
                        "getString" -> value.toString()
                        "getTimestamp" -> Timestamp.valueOf(NOW)
                        else -> value
                    }
                }
                else -> nothing(method)
            }
        }
    }

    private fun value(column: String, sql: String, row: Int): Any? {
        val name = column.substringAfterLast(' ').substringAfterLast('.').trim('`', '"', ')')
        return when {
            name in listOf("placed_at", "changed_at") -> NOW
            name == "day" -> NOW.toLocalDate()
            name == "code" || name == "receipt_id" -> CODE
            name == "status" -> "NEW"
            name in TEXTS -> "old"
            name == "is_open" -> row % 2 == 1
            name in listOf("price", "total") -> BigDecimal.ONE
            // Another customer than the first one, unless the query asks for that.
            name == "buyer_id" && "WHERE orders.buyer_id" !in sql -> row + 6
            name == "id" && column.startsWith("tags.") -> row + 10
            else -> row
        }
    }

    private fun selected(sql: String): List<String> {
        val out = mutableListOf("")
        var depth = 0
        for (c in sql.drop("SELECT ".length).removePrefix("DISTINCT ").substringBefore(" FROM ")) {
            if (c == '(') depth++
            if (c == ')') depth--
            if (c == ',' && depth == 0) out += "" else out[out.size - 1] += c.toString()
        }
        return out.map { it.trim() }
    }

    private fun nothing(method: Method): Any? = when (method.returnType) {
        Boolean::class.java -> false
        Int::class.java -> 0
        Long::class.java -> 0L
        else -> null
    }

    private inline fun <reified T> fake(crossinline answer: (Method, Array<Any?>) -> Any?): T {
        val handler = InvocationHandler { _, method, args -> answer(method, args ?: emptyArray()) }
        return Proxy.newProxyInstance(T::class.java.classLoader, arrayOf(T::class.java), handler) as T
    }

    private companion object {
        val NOW: LocalDateTime = LocalDateTime.of(2026, 1, 1, 0, 0)
        val CODE: UUID = UUID.fromString("00000000-0000-0000-0000-000000000001")
        val KEYS = listOf("id")
        val TEXTS = listOf("name", "note", "email", "title", "street", "city", "sku", "label", "text", "iso")
    }
}
