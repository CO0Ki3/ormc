-- FlowService.f01ChangeTwo [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f02ChangeTwoNoTx [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f03SaveInLoop [there]
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
-- FlowService.f04ReplyTo [there]
select p1_0.id,p1_0.title,p1_0.views from post p1_0 where p1_0.id=?
insert into reply (post_id,text) values (?,?)
-- FlowService.f05NewAndOldLines [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
insert into purchase_line (count,product,purchase_id) values (?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
update purchase_line set count=?,product=?,purchase_id=? where id=?
-- FlowService.f06RemoveFirstLine [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
delete from purchase_line where id=?
-- FlowService.f07RemoveLineById [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
delete from purchase_line where id=?
-- FlowService.f08DeletePost [there]
select p1_0.id,p1_0.title,p1_0.views from post p1_0 where p1_0.id=?
delete from post where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- FlowService.f09SaveTwice [there]
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f10SaveThenQuery [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.email=?
-- FlowService.f11ExistsThenSave [there]
select count(*) from sheet s1_0 where s1_0.id=?
select s1_0.id,s1_0.title from sheet s1_0 where s1_0.id=?
insert into sheet (title,id) values (?,?)
-- FlowService.f12ChangeWithHelper [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f13SaveMapped [there]
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
-- FlowService.f14SaveMappedLambda [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
insert into purchase_line (count,product,purchase_id) values (?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
-- FlowService.f15NewPaper [there]
select p1_0.id,p1_0.title from paper p1_0 where p1_0.id=?
insert into paper (title,id) values (?,?)
-- FlowService.f16NewSheet [there]
select s1_0.id,s1_0.title from sheet s1_0 where s1_0.id=?
insert into sheet (title,id) values (?,?)
-- FlowService.f17NewCoupon [there]
insert into coupon (amount,created_at,code) values (?,?,?)
-- FlowService.f18ChangeCoupon [there]
select c1_0.code,c1_0.amount,c1_0.created_at from coupon c1_0 where c1_0.code=?
select c1_0.code,c1_0.amount,c1_0.created_at from coupon c1_0 where c1_0.code=?
update coupon set amount=?,created_at=? where code=?
-- FlowService.f19DeleteNoTx [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
delete from customer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- FlowService.f20DeleteByIdNoTx [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
delete from purchase_line where id=?
delete from purchase_line where id=?
delete from purchase where id=?
-- FlowService.f21DeleteAllBatch [there]
delete from purchase p1_0
-- fails with JdbcSQLIntegrityConstraintViolationException
-- FlowService.f22AddAfterSave [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
insert into purchase (created_at,customer_id,memo,total,updated_at) values (?,?,?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
update purchase set customer_id=?,memo=?,total=?,updated_at=? where id=?
-- FlowService.f23DeleteLineOfLoaded [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
-- FlowService.f24DeleteLineAlone [there]
select pl1_0.id,pl1_0.count,pl1_0.product,pl1_0.purchase_id from purchase_line pl1_0 where pl1_0.id=?
delete from purchase_line where id=?
-- FlowService.f25ReplaceLines [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
insert into purchase_line (count,product,purchase_id) values (?,?,?)
delete from purchase_line where id=?
delete from purchase_line where id=?
-- FlowService.f26DeleteThenSaveLines [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select pl1_0.id,pl1_0.count,pl1_0.product,pl1_0.purchase_id from purchase_line pl1_0 left join purchase p1_0 on p1_0.id=pl1_0.purchase_id where p1_0.id=?
insert into purchase_line (count,product,purchase_id) values (?,?,?)
delete from purchase_line where id=?
delete from purchase_line where id=?
-- FlowService.f27Upsert [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.email=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f27Upsert [none]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.email=?
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
-- FlowService.f28ReplyByReference [there]
insert into reply (post_id,text) values (?,?)
-- FlowService.f29FromRequest [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f29FromRequest [gone]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
-- fails with StaleObjectStateException
-- FlowService.f29FromRequest [null]
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
-- FlowService.f30View [there]
select p1_0.id,p1_0.title,p1_0.views from post p1_0 where p1_0.id=?
update post set title=?,views=? where id=?
-- FlowService.f31Signup [there]
select c1_0.id,c1_0.name from course c1_0 where c1_0.id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
select s1_0.course_id,s1_0.customer_id,s1_0.seat from signup s1_0 where (s1_0.course_id,s1_0.customer_id) in ((?,?))
insert into signup (seat,course_id,customer_id) values (?,?,?)
-- FlowService.f32SignupWithId [there]
select c1_0.id,c1_0.name from course c1_0 where c1_0.id=?
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
select s1_0.course_id,s1_0.customer_id,s1_0.seat from signup s1_0 where (s1_0.course_id,s1_0.customer_id) in ((?,?))
insert into signup (seat,course_id,customer_id) values (?,?,?)
-- FlowService.f33GuardedDelete [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
-- fails with IllegalStateException
-- FlowService.f34SetPlaces [there]
select t1_0.id,t1_0.name from trip t1_0 where t1_0.id=?
delete from trip_places where trip_id=?
insert into trip_places (trip_id,places) values (?,?)
insert into trip_places (trip_id,places) values (?,?)
-- FlowService.f35NewPurchaseWithLines [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
insert into purchase (created_at,customer_id,memo,total,updated_at) values (?,?,?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
insert into purchase_line (count,product,purchase_id) values (?,?,?)
-- FlowService.f36SaveEach [there]
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f37DirtyOnly [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f38DeletePostWithReplies [there]
select p1_0.id,p1_0.title,p1_0.views from post p1_0 where p1_0.id=?
select r1_0.post_id,r1_0.id,r1_0.text from reply r1_0 where r1_0.post_id=?
delete from reply where id=?
delete from reply where id=?
delete from post where id=?
-- FlowService.f39ChangeNoTxLines [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0 where p1_0.id=?
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at,l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase p1_0 left join purchase_line l1_0 on p1_0.id=l1_0.purchase_id where p1_0.id=?
update purchase set customer_id=?,memo=?,total=?,updated_at=? where id=?
-- FlowService.f40MapSave [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f41InTemplate [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
update customer set email=?,name=?,updated_at=? where id=?
-- FlowService.f42DeleteAllOneByOne [there]
select p1_0.id,p1_0.created_at,p1_0.customer_id,p1_0.memo,p1_0.total,p1_0.updated_at from purchase p1_0
select l1_0.purchase_id,l1_0.id,l1_0.count,l1_0.product from purchase_line l1_0 where l1_0.purchase_id=?
delete from purchase_line where id=?
delete from purchase_line where id=?
delete from purchase where id=?
-- FlowService.f43NewCouponIfNone [there]
select c1_0.code,c1_0.amount,c1_0.created_at from coupon c1_0 where c1_0.code=?
update coupon set amount=?,created_at=? where code=?
-- FlowService.f43NewCouponIfNone [none]
select c1_0.code,c1_0.amount,c1_0.created_at from coupon c1_0 where c1_0.code=?
insert into coupon (amount,created_at,code) values (?,?,?)
-- FlowService.f44CountBySave [there]
select c1_0.id from customer c1_0 where c1_0.name=? fetch first ? rows only
insert into customer (created_at,email,name,updated_at) values (?,?,?,?)
-- FlowService.f45ReadPlace [there]
select t1_0.id,t1_0.name,t1_0.place_row,t1_0.seat from ticket t1_0 where t1_0.id=?
-- FlowService.f46FillPlace [there]
select t1_0.id,t1_0.name,t1_0.place_row,t1_0.seat from ticket t1_0 where t1_0.id=?
update ticket set name=?,place_row=?,seat=? where id=?
-- FlowService.f46FillPlace [filled]
select t1_0.id,t1_0.name,t1_0.place_row,t1_0.seat from ticket t1_0 where t1_0.id=?
update ticket set name=?,place_row=?,seat=? where id=?
-- FlowService.f47EmptyPlace [there]
select t1_0.id,t1_0.name,t1_0.place_row,t1_0.seat from ticket t1_0 where t1_0.id=?
-- FlowService.f47EmptyPlace [filled]
select t1_0.id,t1_0.name,t1_0.place_row,t1_0.seat from ticket t1_0 where t1_0.id=?
update ticket set name=?,place_row=?,seat=? where id=?
-- FlowService.f48ChangeReadOnly [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.id=?
-- FlowService.f49ChangeFoundByEmail [there]
select c1_0.id,c1_0.created_at,c1_0.email,c1_0.name,c1_0.updated_at from customer c1_0 where c1_0.email=?
update customer set email=?,name=?,updated_at=? where id=?
