package shop;

import static org.jooq.impl.DSL.*;
import static shop.Tables.ORDERS;

import java.util.List;
import org.jooq.DSLContext;
import org.jooq.impl.DSL;

/** SQL that the code writes itself. */
public class Texts {
    private final DSLContext dsl;

    public Texts(DSLContext dsl) {
        this.dsl = dsl;
    }

    public void sent(Long id) {
        dsl.fetch("select 1");
        dsl.fetchOne("select * from orders where id = ?", id);
        dsl.fetchOptional("select * from orders where id = {0}", val(id));
        dsl.fetchValue("select count(*) from orders");
        dsl.resultQuery("select * from orders where id = ? and status = ?", id, "a").fetch();
        dsl.resultQuery("select {0} from {1}", ORDERS.ID, ORDERS).fetch();
        dsl.query("delete from orders where status = ?", "a").execute();
        dsl.execute("update orders set status = 'it''s ?' where id = ?", id);
        dsl.execute(sql("delete from {0}", ORDERS));
        dsl.execute("set x = 1");
        dsl.fetch(sql("select * from orders where id = {0}", id));
        dsl.fetch("""
            select *
            from orders
            where id = ?
            """, id);
    }

    public void bound(Long id) {
        dsl.query("delete from orders where id = ?", id).bind(1, 5L).execute();
        dsl.fetch("select * from orders where a in ({0})", list(val(1), val(2)));
    }

    public void put(String status) {
        String sql = "select * from orders where 1 = 1";
        if (status != null) {
            sql += " and status = ?";
        }
        if (status != null) {
            dsl.fetch(sql, status);
        } else {
            dsl.fetch(sql);
        }
    }

    public void parts() {
        dsl.select(field("count(*)")).from("orders").where("status = 'a'").groupBy(field("status")).orderBy(field("status").desc()).fetch();
        dsl.select().from("orders o join lines l on l.order_id = o.id").where(field("o.id").in(1, 2)).fetch();
        dsl.selectFrom("orders").where(field("id").eq(5)).fetch();
        dsl.select(field("a"), field("b").as("c")).from(table("x").as("y")).join(table("z")).on(field("y.id").eq(field("z.id"))).fetch();
        dsl.select(count()).from(table("f({0})", val(1)).as("g")).fetch();
        dsl.select(field("a", String.class)).from(table("orders")).where(field("a", String.class).eq("x")).fetch();
    }

    public void many(List<Long> ids) {
        dsl.fetch("select * from orders where id in ({0})", list(ids.stream().map(DSL::val).toList()));
    }
}
