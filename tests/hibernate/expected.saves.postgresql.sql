-- MugCalls.count [there, there empty, gone]
select count(*) from mug m1_0
-- flush
-- MugCalls.delete [new, new empty]
-- flush
-- MugCalls.delete [same, same empty, changed, changed empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- MugCalls.delete [loaded, loaded changed]
-- flush
delete from mug where id=?
-- MugCalls.delete [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.deleteAll [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0
-- flush
delete from mug where id=?
delete from mug where id=?
-- MugCalls.deleteAll [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0
-- flush
-- MugCalls.deleteAllById [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
delete from mug where id=?
-- MugCalls.deleteAllById [loaded]
-- flush
delete from mug where id=?
delete from mug where id=?
-- MugCalls.deleteAllById [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from mug m1_0 where m1_0.id in (?,?)
-- flush
-- MugCalls.deleteAllInBatch [there, there empty, gone]
delete from mug m1_0
-- flush
-- MugCalls.deleteById [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- MugCalls.deleteById [loaded]
-- flush
delete from mug where id=?
-- MugCalls.deleteById [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.deleteByName [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.name=?
-- flush
delete from mug where id=?
-- MugCalls.deleteByName [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.name=?
-- flush
-- MugCalls.deleteThese [new, new empty]
-- flush
-- MugCalls.deleteThese [same, same empty, changed, changed empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
delete from mug where id=?
-- MugCalls.deleteThese [loaded, loaded changed]
-- flush
delete from mug where id=?
delete from mug where id=?
-- MugCalls.deleteThese [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- MugCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from mug m1_0 where m1_0.id=? or m1_0.id=?
-- flush
-- MugCalls.deleteTheseInBatch [loaded changed]
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
delete from mug m1_0 where m1_0.id=? or m1_0.id=?
-- flush
-- MugCalls.dropByName [there, there empty, gone]
delete from mug m1_0 where m1_0.name=?
-- flush
-- MugCalls.existsById [there, there empty, loaded, gone]
select count(*) from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.find [there, there empty, gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.find [loaded]
-- flush
-- MugCalls.findAll [there, there empty, gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0
-- flush
-- MugCalls.findAllById [there, there empty, loaded, gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id in (?,?)
-- flush
-- MugCalls.findAllSorted [there, there empty, gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 order by m1_0.name
-- flush
-- MugCalls.findAndDelete [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- MugCalls.findAndDelete [loaded]
-- flush
delete from mug where id=?
-- MugCalls.findAndDelete [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with NoSuchElementException
-- MugCalls.findAndSave [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.findAndSave [loaded]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.findAndSave [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with NoSuchElementException
-- MugCalls.findById [there, there empty, gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.findById [loaded]
-- flush
-- MugCalls.findPage [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 offset ? rows fetch first ? rows only
select count(m1_0.id) from mug m1_0
-- flush
-- MugCalls.findPage [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 offset ? rows fetch first ? rows only
-- flush
-- MugCalls.findTwice [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.findTwice [loaded]
-- flush
-- MugCalls.findTwice [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.getReference [there, there empty, loaded, gone]
-- flush
-- MugCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- MugCalls.merge [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.merge [same, same empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.merge [changed, changed empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.merge [loaded]
-- flush
-- MugCalls.merge [loaded changed]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.merge [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- MugCalls.persist [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- MugCalls.persist [loaded]
-- flush
-- MugCalls.persist [loaded changed]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.remove [new, new empty]
-- flush
-- MugCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from mug where id=?
-- MugCalls.remove [gone]
-- flush
delete from mug where id=?
-- fails with StaleObjectStateException
-- MugCalls.removeByName [there, there empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.name=?
-- flush
delete from mug where id=?
-- MugCalls.removeByName [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.name=?
-- flush
-- MugCalls.save [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.save [same, same empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.save [changed, changed empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.save [loaded]
-- flush
-- MugCalls.save [loaded changed]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.save [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- MugCalls.saveAll [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.saveAll [same, same empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.saveAll [changed, changed empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.saveAll [loaded]
-- flush
-- MugCalls.saveAll [loaded changed]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.saveAll [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- MugCalls.saveAndFlush [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.saveAndFlush [same, same empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.saveAndFlush [changed, changed empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- flush
-- MugCalls.saveAndFlush [loaded]
-- flush
-- MugCalls.saveAndFlush [loaded changed]
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- flush
-- MugCalls.saveAndFlush [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- MugCalls.saveTwice [new, new empty]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- MugCalls.saveTwice [same, same empty, unread]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- MugCalls.saveTwice [changed, changed empty]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.saveTwice [loaded]
-- flush
-- MugCalls.saveTwice [loaded changed]
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- MugCalls.saveTwice [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- CupCalls.count [there, there empty, gone]
select count(*) from cup c1_0
-- flush
-- CupCalls.delete [new, new empty]
-- flush
-- CupCalls.delete [same, same empty, changed, changed empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
delete from cup where id=?
-- CupCalls.delete [loaded, loaded changed]
-- flush
delete from cup where id=?
-- CupCalls.delete [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.deleteAll [there, there empty]
select c1_0.id,c1_0.name from cup c1_0
-- flush
delete from cup where id=?
delete from cup where id=?
-- CupCalls.deleteAll [gone]
select c1_0.id,c1_0.name from cup c1_0
-- flush
-- CupCalls.deleteAllById [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
delete from cup where id=?
delete from cup where id=?
-- CupCalls.deleteAllById [loaded]
-- flush
delete from cup where id=?
delete from cup where id=?
-- CupCalls.deleteAllById [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from cup c1_0 where c1_0.id in (?,?)
-- flush
-- CupCalls.deleteAllInBatch [there, there empty, gone]
delete from cup c1_0
-- flush
-- CupCalls.deleteById [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
delete from cup where id=?
-- CupCalls.deleteById [loaded]
-- flush
delete from cup where id=?
-- CupCalls.deleteById [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.deleteByName [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.name=?
-- flush
delete from cup where id=?
-- CupCalls.deleteByName [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.name=?
-- flush
-- CupCalls.deleteThese [new, new empty]
-- flush
-- CupCalls.deleteThese [same, same empty, changed, changed empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
delete from cup where id=?
delete from cup where id=?
-- CupCalls.deleteThese [loaded, loaded changed]
-- flush
delete from cup where id=?
delete from cup where id=?
-- CupCalls.deleteThese [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- CupCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from cup c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CupCalls.deleteTheseInBatch [loaded changed]
update cup set name=? where id=?
update cup set name=? where id=?
delete from cup c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CupCalls.dropByName [there, there empty, gone]
delete from cup c1_0 where c1_0.name=?
-- flush
-- CupCalls.existsById [there, there empty, loaded, gone]
select count(*) from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.find [there, there empty, gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.find [loaded]
-- flush
-- CupCalls.findAll [there, there empty, gone]
select c1_0.id,c1_0.name from cup c1_0
-- flush
-- CupCalls.findAllById [there, there empty, loaded, gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id in (?,?)
-- flush
-- CupCalls.findAllSorted [there, there empty, gone]
select c1_0.id,c1_0.name from cup c1_0 order by c1_0.name
-- flush
-- CupCalls.findAndDelete [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
delete from cup where id=?
-- CupCalls.findAndDelete [loaded]
-- flush
delete from cup where id=?
-- CupCalls.findAndDelete [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CupCalls.findAndSave [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
update cup set name=? where id=?
-- CupCalls.findAndSave [loaded]
-- flush
update cup set name=? where id=?
-- CupCalls.findAndSave [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CupCalls.findById [there, there empty, gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.findById [loaded]
-- flush
-- CupCalls.findPage [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 offset ? rows fetch first ? rows only
select count(c1_0.id) from cup c1_0
-- flush
-- CupCalls.findPage [gone]
select c1_0.id,c1_0.name from cup c1_0 offset ? rows fetch first ? rows only
-- flush
-- CupCalls.findTwice [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.findTwice [loaded]
-- flush
-- CupCalls.findTwice [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.getReference [there, there empty, loaded, gone]
-- flush
-- CupCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- CupCalls.merge [new, new empty]
select nextval('cup_seq')
-- flush
insert into cup (name,id) values (?,?)
-- CupCalls.merge [same, same empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.merge [changed, changed empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
update cup set name=? where id=?
-- CupCalls.merge [loaded]
-- flush
-- CupCalls.merge [loaded changed]
-- flush
update cup set name=? where id=?
-- CupCalls.merge [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CupCalls.persist [new, new empty]
select nextval('cup_seq')
-- flush
insert into cup (name,id) values (?,?)
-- CupCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- CupCalls.persist [loaded]
-- flush
-- CupCalls.persist [loaded changed]
-- flush
update cup set name=? where id=?
-- CupCalls.remove [new, new empty]
-- flush
-- CupCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from cup where id=?
-- CupCalls.remove [gone]
-- flush
delete from cup where id=?
-- fails with StaleObjectStateException
-- CupCalls.removeByName [there, there empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.name=?
-- flush
delete from cup where id=?
-- CupCalls.removeByName [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.name=?
-- flush
-- CupCalls.save [new, new empty]
select nextval('cup_seq')
-- flush
insert into cup (name,id) values (?,?)
-- CupCalls.save [same, same empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.save [changed, changed empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
update cup set name=? where id=?
-- CupCalls.save [loaded]
-- flush
-- CupCalls.save [loaded changed]
-- flush
update cup set name=? where id=?
-- CupCalls.save [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CupCalls.saveAll [new, new empty]
select nextval('cup_seq')
select nextval('cup_seq')
-- flush
insert into cup (name,id) values (?,?)
insert into cup (name,id) values (?,?)
-- CupCalls.saveAll [same, same empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.saveAll [changed, changed empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
update cup set name=? where id=?
update cup set name=? where id=?
-- CupCalls.saveAll [loaded]
-- flush
-- CupCalls.saveAll [loaded changed]
-- flush
update cup set name=? where id=?
update cup set name=? where id=?
-- CupCalls.saveAll [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CupCalls.saveAndFlush [new, new empty]
select nextval('cup_seq')
insert into cup (name,id) values (?,?)
-- flush
-- CupCalls.saveAndFlush [same, same empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.saveAndFlush [changed, changed empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
update cup set name=? where id=?
-- flush
-- CupCalls.saveAndFlush [loaded]
-- flush
-- CupCalls.saveAndFlush [loaded changed]
update cup set name=? where id=?
-- flush
-- CupCalls.saveAndFlush [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CupCalls.saveTwice [new, new empty]
select nextval('cup_seq')
-- flush
insert into cup (name,id) values (?,?)
-- CupCalls.saveTwice [same, same empty, unread]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
-- CupCalls.saveTwice [changed, changed empty]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- flush
update cup set name=? where id=?
-- CupCalls.saveTwice [loaded]
-- flush
-- CupCalls.saveTwice [loaded changed]
-- flush
update cup set name=? where id=?
-- CupCalls.saveTwice [gone]
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cup c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- JarCalls.count [there, there empty, gone]
select count(*) from jar j1_0
-- flush
-- JarCalls.delete [new, new empty]
-- flush
-- JarCalls.delete [same, same empty, changed, changed empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
delete from jar where id=?
-- JarCalls.delete [loaded, loaded changed]
-- flush
delete from jar where id=?
-- JarCalls.delete [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.deleteAll [there, there empty]
select j1_0.id,j1_0.name from jar j1_0
-- flush
delete from jar where id=?
delete from jar where id=?
-- JarCalls.deleteAll [gone]
select j1_0.id,j1_0.name from jar j1_0
-- flush
-- JarCalls.deleteAllById [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
delete from jar where id=?
delete from jar where id=?
-- JarCalls.deleteAllById [loaded]
-- flush
delete from jar where id=?
delete from jar where id=?
-- JarCalls.deleteAllById [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from jar j1_0 where j1_0.id in (?,?)
-- flush
-- JarCalls.deleteAllInBatch [there, there empty, gone]
delete from jar j1_0
-- flush
-- JarCalls.deleteById [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
delete from jar where id=?
-- JarCalls.deleteById [loaded]
-- flush
delete from jar where id=?
-- JarCalls.deleteById [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.deleteByName [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.name=?
-- flush
delete from jar where id=?
-- JarCalls.deleteByName [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.name=?
-- flush
-- JarCalls.deleteThese [new, new empty]
-- flush
-- JarCalls.deleteThese [same, same empty, changed, changed empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
delete from jar where id=?
delete from jar where id=?
-- JarCalls.deleteThese [loaded, loaded changed]
-- flush
delete from jar where id=?
delete from jar where id=?
-- JarCalls.deleteThese [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- JarCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from jar j1_0 where j1_0.id=? or j1_0.id=?
-- flush
-- JarCalls.deleteTheseInBatch [loaded changed]
update jar set name=? where id=?
update jar set name=? where id=?
delete from jar j1_0 where j1_0.id=? or j1_0.id=?
-- flush
-- JarCalls.dropByName [there, there empty, gone]
delete from jar j1_0 where j1_0.name=?
-- flush
-- JarCalls.existsById [there, there empty, loaded, gone]
select count(*) from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.find [there, there empty, gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.find [loaded]
-- flush
-- JarCalls.findAll [there, there empty, gone]
select j1_0.id,j1_0.name from jar j1_0
-- flush
-- JarCalls.findAllById [there, there empty, loaded, gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id in (?,?)
-- flush
-- JarCalls.findAllSorted [there, there empty, gone]
select j1_0.id,j1_0.name from jar j1_0 order by j1_0.name
-- flush
-- JarCalls.findAndDelete [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
delete from jar where id=?
-- JarCalls.findAndDelete [loaded]
-- flush
delete from jar where id=?
-- JarCalls.findAndDelete [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with NoSuchElementException
-- JarCalls.findAndSave [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
update jar set name=? where id=?
-- JarCalls.findAndSave [loaded]
-- flush
update jar set name=? where id=?
-- JarCalls.findAndSave [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with NoSuchElementException
-- JarCalls.findById [there, there empty, gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.findById [loaded]
-- flush
-- JarCalls.findPage [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 offset ? rows fetch first ? rows only
select count(j1_0.id) from jar j1_0
-- flush
-- JarCalls.findPage [gone]
select j1_0.id,j1_0.name from jar j1_0 offset ? rows fetch first ? rows only
-- flush
-- JarCalls.findTwice [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.findTwice [loaded]
-- flush
-- JarCalls.findTwice [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.getReference [there, there empty, loaded, gone]
-- flush
-- JarCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- JarCalls.merge [new, new empty]
select nextval('jar_numbers')
-- flush
insert into jar (name,id) values (?,?)
-- JarCalls.merge [same, same empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.merge [changed, changed empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
update jar set name=? where id=?
-- JarCalls.merge [loaded]
-- flush
-- JarCalls.merge [loaded changed]
-- flush
update jar set name=? where id=?
-- JarCalls.merge [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with OptimisticLockException
-- JarCalls.persist [new, new empty]
select nextval('jar_numbers')
-- flush
insert into jar (name,id) values (?,?)
-- JarCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- JarCalls.persist [loaded]
-- flush
-- JarCalls.persist [loaded changed]
-- flush
update jar set name=? where id=?
-- JarCalls.remove [new, new empty]
-- flush
-- JarCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from jar where id=?
-- JarCalls.remove [gone]
-- flush
delete from jar where id=?
-- fails with StaleObjectStateException
-- JarCalls.removeByName [there, there empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.name=?
-- flush
delete from jar where id=?
-- JarCalls.removeByName [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.name=?
-- flush
-- JarCalls.save [new, new empty]
select nextval('jar_numbers')
-- flush
insert into jar (name,id) values (?,?)
-- JarCalls.save [same, same empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.save [changed, changed empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
update jar set name=? where id=?
-- JarCalls.save [loaded]
-- flush
-- JarCalls.save [loaded changed]
-- flush
update jar set name=? where id=?
-- JarCalls.save [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with OptimisticLockException
-- JarCalls.saveAll [new, new empty]
select nextval('jar_numbers')
select nextval('jar_numbers')
-- flush
insert into jar (name,id) values (?,?)
insert into jar (name,id) values (?,?)
-- JarCalls.saveAll [same, same empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.saveAll [changed, changed empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
update jar set name=? where id=?
update jar set name=? where id=?
-- JarCalls.saveAll [loaded]
-- flush
-- JarCalls.saveAll [loaded changed]
-- flush
update jar set name=? where id=?
update jar set name=? where id=?
-- JarCalls.saveAll [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with OptimisticLockException
-- JarCalls.saveAndFlush [new, new empty]
select nextval('jar_numbers')
insert into jar (name,id) values (?,?)
-- flush
-- JarCalls.saveAndFlush [same, same empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.saveAndFlush [changed, changed empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
update jar set name=? where id=?
-- flush
-- JarCalls.saveAndFlush [loaded]
-- flush
-- JarCalls.saveAndFlush [loaded changed]
update jar set name=? where id=?
-- flush
-- JarCalls.saveAndFlush [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with OptimisticLockException
-- JarCalls.saveTwice [new, new empty]
select nextval('jar_numbers')
-- flush
insert into jar (name,id) values (?,?)
-- JarCalls.saveTwice [same, same empty, unread]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
-- JarCalls.saveTwice [changed, changed empty]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- flush
update jar set name=? where id=?
-- JarCalls.saveTwice [loaded]
-- flush
-- JarCalls.saveTwice [loaded changed]
-- flush
update jar set name=? where id=?
-- JarCalls.saveTwice [gone]
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
select j1_0.id,j1_0.name from jar j1_0 where j1_0.id=?
-- fails with OptimisticLockException
-- PotCalls.count [there, there empty, gone]
select count(*) from pot p1_0
-- flush
-- PotCalls.delete [new, new empty]
-- flush
-- PotCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
delete from pot where id=?
-- PotCalls.delete [loaded, loaded changed]
-- flush
delete from pot where id=?
-- PotCalls.delete [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.deleteAll [there, there empty]
select p1_0.id,p1_0.name from pot p1_0
-- flush
delete from pot where id=?
delete from pot where id=?
-- PotCalls.deleteAll [gone]
select p1_0.id,p1_0.name from pot p1_0
-- flush
-- PotCalls.deleteAllById [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
delete from pot where id=?
delete from pot where id=?
-- PotCalls.deleteAllById [loaded]
-- flush
delete from pot where id=?
delete from pot where id=?
-- PotCalls.deleteAllById [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from pot p1_0 where p1_0.id in (?,?)
-- flush
-- PotCalls.deleteAllInBatch [there, there empty, gone]
delete from pot p1_0
-- flush
-- PotCalls.deleteById [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
delete from pot where id=?
-- PotCalls.deleteById [loaded]
-- flush
delete from pot where id=?
-- PotCalls.deleteById [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.deleteByName [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.name=?
-- flush
delete from pot where id=?
-- PotCalls.deleteByName [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.name=?
-- flush
-- PotCalls.deleteThese [new, new empty]
-- flush
-- PotCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
delete from pot where id=?
delete from pot where id=?
-- PotCalls.deleteThese [loaded, loaded changed]
-- flush
delete from pot where id=?
delete from pot where id=?
-- PotCalls.deleteThese [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- PotCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from pot p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PotCalls.deleteTheseInBatch [loaded changed]
update pot set name=? where id=?
update pot set name=? where id=?
delete from pot p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PotCalls.dropByName [there, there empty, gone]
delete from pot p1_0 where p1_0.name=?
-- flush
-- PotCalls.existsById [there, there empty, loaded, gone]
select count(*) from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.find [there, there empty, gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.find [loaded]
-- flush
-- PotCalls.findAll [there, there empty, gone]
select p1_0.id,p1_0.name from pot p1_0
-- flush
-- PotCalls.findAllById [there, there empty, loaded, gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id in (?,?)
-- flush
-- PotCalls.findAllSorted [there, there empty, gone]
select p1_0.id,p1_0.name from pot p1_0 order by p1_0.name
-- flush
-- PotCalls.findAndDelete [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
delete from pot where id=?
-- PotCalls.findAndDelete [loaded]
-- flush
delete from pot where id=?
-- PotCalls.findAndDelete [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PotCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
update pot set name=? where id=?
-- PotCalls.findAndSave [loaded]
-- flush
update pot set name=? where id=?
-- PotCalls.findAndSave [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PotCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.findById [loaded]
-- flush
-- PotCalls.findPage [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 offset ? rows fetch first ? rows only
select count(p1_0.id) from pot p1_0
-- flush
-- PotCalls.findPage [gone]
select p1_0.id,p1_0.name from pot p1_0 offset ? rows fetch first ? rows only
-- flush
-- PotCalls.findTwice [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.findTwice [loaded]
-- flush
-- PotCalls.findTwice [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PotCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PotCalls.merge [new, new empty]
select nextval('pot_numbers')
-- flush
insert into pot (name,id) values (?,?)
-- PotCalls.merge [same, same empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.merge [changed, changed empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
update pot set name=? where id=?
-- PotCalls.merge [loaded]
-- flush
-- PotCalls.merge [loaded changed]
-- flush
update pot set name=? where id=?
-- PotCalls.merge [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PotCalls.persist [new, new empty]
select nextval('pot_numbers')
-- flush
insert into pot (name,id) values (?,?)
-- PotCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- PotCalls.persist [loaded]
-- flush
-- PotCalls.persist [loaded changed]
-- flush
update pot set name=? where id=?
-- PotCalls.remove [new, new empty]
-- flush
-- PotCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from pot where id=?
-- PotCalls.remove [gone]
-- flush
delete from pot where id=?
-- fails with StaleObjectStateException
-- PotCalls.removeByName [there, there empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.name=?
-- flush
delete from pot where id=?
-- PotCalls.removeByName [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.name=?
-- flush
-- PotCalls.save [new, new empty]
select nextval('pot_numbers')
-- flush
insert into pot (name,id) values (?,?)
-- PotCalls.save [same, same empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.save [changed, changed empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
update pot set name=? where id=?
-- PotCalls.save [loaded]
-- flush
-- PotCalls.save [loaded changed]
-- flush
update pot set name=? where id=?
-- PotCalls.save [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PotCalls.saveAll [new, new empty]
select nextval('pot_numbers')
select nextval('pot_numbers')
-- flush
insert into pot (name,id) values (?,?)
insert into pot (name,id) values (?,?)
-- PotCalls.saveAll [same, same empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.saveAll [changed, changed empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
update pot set name=? where id=?
update pot set name=? where id=?
-- PotCalls.saveAll [loaded]
-- flush
-- PotCalls.saveAll [loaded changed]
-- flush
update pot set name=? where id=?
update pot set name=? where id=?
-- PotCalls.saveAll [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PotCalls.saveAndFlush [new, new empty]
select nextval('pot_numbers')
insert into pot (name,id) values (?,?)
-- flush
-- PotCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.saveAndFlush [changed, changed empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
update pot set name=? where id=?
-- flush
-- PotCalls.saveAndFlush [loaded]
-- flush
-- PotCalls.saveAndFlush [loaded changed]
update pot set name=? where id=?
-- flush
-- PotCalls.saveAndFlush [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PotCalls.saveTwice [new, new empty]
select nextval('pot_numbers')
-- flush
insert into pot (name,id) values (?,?)
-- PotCalls.saveTwice [same, same empty, unread]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
-- PotCalls.saveTwice [changed, changed empty]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- flush
update pot set name=? where id=?
-- PotCalls.saveTwice [loaded]
-- flush
-- PotCalls.saveTwice [loaded changed]
-- flush
update pot set name=? where id=?
-- PotCalls.saveTwice [gone]
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pot p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PanCalls.count [there, there empty, gone]
select count(*) from pan p1_0
-- flush
-- PanCalls.delete [new, new empty]
-- flush
-- PanCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
delete from pan where id=?
-- PanCalls.delete [loaded, loaded changed]
-- flush
delete from pan where id=?
-- PanCalls.delete [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.deleteAll [there, there empty]
select p1_0.id,p1_0.name from pan p1_0
-- flush
delete from pan where id=?
delete from pan where id=?
-- PanCalls.deleteAll [gone]
select p1_0.id,p1_0.name from pan p1_0
-- flush
-- PanCalls.deleteAllById [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
delete from pan where id=?
delete from pan where id=?
-- PanCalls.deleteAllById [loaded]
-- flush
delete from pan where id=?
delete from pan where id=?
-- PanCalls.deleteAllById [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from pan p1_0 where p1_0.id in (?,?)
-- flush
-- PanCalls.deleteAllInBatch [there, there empty, gone]
delete from pan p1_0
-- flush
-- PanCalls.deleteById [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
delete from pan where id=?
-- PanCalls.deleteById [loaded]
-- flush
delete from pan where id=?
-- PanCalls.deleteById [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.deleteByName [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.name=?
-- flush
delete from pan where id=?
-- PanCalls.deleteByName [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.name=?
-- flush
-- PanCalls.deleteThese [new, new empty]
-- flush
-- PanCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
delete from pan where id=?
delete from pan where id=?
-- PanCalls.deleteThese [loaded, loaded changed]
-- flush
delete from pan where id=?
delete from pan where id=?
-- PanCalls.deleteThese [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- PanCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from pan p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PanCalls.deleteTheseInBatch [loaded changed]
update pan set name=? where id=?
update pan set name=? where id=?
delete from pan p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PanCalls.dropByName [there, there empty, gone]
delete from pan p1_0 where p1_0.name=?
-- flush
-- PanCalls.existsById [there, there empty, loaded, gone]
select count(*) from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.find [there, there empty, gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.find [loaded]
-- flush
-- PanCalls.findAll [there, there empty, gone]
select p1_0.id,p1_0.name from pan p1_0
-- flush
-- PanCalls.findAllById [there, there empty, loaded, gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id in (?,?)
-- flush
-- PanCalls.findAllSorted [there, there empty, gone]
select p1_0.id,p1_0.name from pan p1_0 order by p1_0.name
-- flush
-- PanCalls.findAndDelete [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
delete from pan where id=?
-- PanCalls.findAndDelete [loaded]
-- flush
delete from pan where id=?
-- PanCalls.findAndDelete [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PanCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
update pan set name=? where id=?
-- PanCalls.findAndSave [loaded]
-- flush
update pan set name=? where id=?
-- PanCalls.findAndSave [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PanCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.findById [loaded]
-- flush
-- PanCalls.findPage [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 offset ? rows fetch first ? rows only
select count(p1_0.id) from pan p1_0
-- flush
-- PanCalls.findPage [gone]
select p1_0.id,p1_0.name from pan p1_0 offset ? rows fetch first ? rows only
-- flush
-- PanCalls.findTwice [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.findTwice [loaded]
-- flush
-- PanCalls.findTwice [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PanCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PanCalls.merge [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
-- flush
insert into pan (name,id) values (?,?)
-- PanCalls.merge [same, same empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.merge [changed, changed empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
update pan set name=? where id=?
-- PanCalls.merge [loaded]
-- flush
-- PanCalls.merge [loaded changed]
-- flush
update pan set name=? where id=?
-- PanCalls.merge [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PanCalls.persist [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
-- flush
insert into pan (name,id) values (?,?)
-- PanCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- PanCalls.persist [loaded]
-- flush
-- PanCalls.persist [loaded changed]
-- flush
update pan set name=? where id=?
-- PanCalls.remove [new, new empty]
-- flush
-- PanCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from pan where id=?
-- PanCalls.remove [gone]
-- flush
delete from pan where id=?
-- fails with StaleObjectStateException
-- PanCalls.removeByName [there, there empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.name=?
-- flush
delete from pan where id=?
-- PanCalls.removeByName [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.name=?
-- flush
-- PanCalls.save [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
-- flush
insert into pan (name,id) values (?,?)
-- PanCalls.save [same, same empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.save [changed, changed empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
update pan set name=? where id=?
-- PanCalls.save [loaded]
-- flush
-- PanCalls.save [loaded changed]
-- flush
update pan set name=? where id=?
-- PanCalls.save [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PanCalls.saveAll [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
-- flush
insert into pan (name,id) values (?,?)
insert into pan (name,id) values (?,?)
-- PanCalls.saveAll [same, same empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.saveAll [changed, changed empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
update pan set name=? where id=?
update pan set name=? where id=?
-- PanCalls.saveAll [loaded]
-- flush
-- PanCalls.saveAll [loaded changed]
-- flush
update pan set name=? where id=?
update pan set name=? where id=?
-- PanCalls.saveAll [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PanCalls.saveAndFlush [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
insert into pan (name,id) values (?,?)
-- flush
-- PanCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.saveAndFlush [changed, changed empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
update pan set name=? where id=?
-- flush
-- PanCalls.saveAndFlush [loaded]
-- flush
-- PanCalls.saveAndFlush [loaded changed]
update pan set name=? where id=?
-- flush
-- PanCalls.saveAndFlush [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PanCalls.saveTwice [new, new empty]
select tbl.next_val from hibernate_sequences tbl where tbl.sequence_name=? for update of tbl
update hibernate_sequences set next_val=?  where next_val=? and sequence_name=?
-- flush
insert into pan (name,id) values (?,?)
-- PanCalls.saveTwice [same, same empty, unread]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
-- PanCalls.saveTwice [changed, changed empty]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- flush
update pan set name=? where id=?
-- PanCalls.saveTwice [loaded]
-- flush
-- PanCalls.saveTwice [loaded changed]
-- flush
update pan set name=? where id=?
-- PanCalls.saveTwice [gone]
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
select p1_0.id,p1_0.name from pan p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- LidCalls.count [there, there empty, gone]
select count(*) from lid l1_0
-- flush
-- LidCalls.delete [new, new empty]
-- flush
-- LidCalls.delete [same, same empty, changed, changed empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
delete from lid where id=?
-- LidCalls.delete [loaded, loaded changed]
-- flush
delete from lid where id=?
-- LidCalls.delete [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.deleteAll [there, there empty]
select l1_0.id,l1_0.name from lid l1_0
-- flush
delete from lid where id=?
delete from lid where id=?
-- LidCalls.deleteAll [gone]
select l1_0.id,l1_0.name from lid l1_0
-- flush
-- LidCalls.deleteAllById [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
delete from lid where id=?
delete from lid where id=?
-- LidCalls.deleteAllById [loaded]
-- flush
delete from lid where id=?
delete from lid where id=?
-- LidCalls.deleteAllById [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from lid l1_0 where l1_0.id in (?,?)
-- flush
-- LidCalls.deleteAllInBatch [there, there empty, gone]
delete from lid l1_0
-- flush
-- LidCalls.deleteById [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
delete from lid where id=?
-- LidCalls.deleteById [loaded]
-- flush
delete from lid where id=?
-- LidCalls.deleteById [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.deleteByName [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.name=?
-- flush
delete from lid where id=?
-- LidCalls.deleteByName [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.name=?
-- flush
-- LidCalls.deleteThese [new, new empty]
-- flush
-- LidCalls.deleteThese [same, same empty, changed, changed empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
delete from lid where id=?
delete from lid where id=?
-- LidCalls.deleteThese [loaded, loaded changed]
-- flush
delete from lid where id=?
delete from lid where id=?
-- LidCalls.deleteThese [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- LidCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from lid l1_0 where l1_0.id=? or l1_0.id=?
-- flush
-- LidCalls.deleteTheseInBatch [loaded changed]
update lid set name=? where id=?
update lid set name=? where id=?
delete from lid l1_0 where l1_0.id=? or l1_0.id=?
-- flush
-- LidCalls.dropByName [there, there empty, gone]
delete from lid l1_0 where l1_0.name=?
-- flush
-- LidCalls.existsById [there, there empty, loaded, gone]
select count(*) from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.find [there, there empty, gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.find [loaded]
-- flush
-- LidCalls.findAll [there, there empty, gone]
select l1_0.id,l1_0.name from lid l1_0
-- flush
-- LidCalls.findAllById [there, there empty, loaded, gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id in (?,?)
-- flush
-- LidCalls.findAllSorted [there, there empty, gone]
select l1_0.id,l1_0.name from lid l1_0 order by l1_0.name
-- flush
-- LidCalls.findAndDelete [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
delete from lid where id=?
-- LidCalls.findAndDelete [loaded]
-- flush
delete from lid where id=?
-- LidCalls.findAndDelete [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LidCalls.findAndSave [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
update lid set name=? where id=?
-- LidCalls.findAndSave [loaded]
-- flush
update lid set name=? where id=?
-- LidCalls.findAndSave [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LidCalls.findById [there, there empty, gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.findById [loaded]
-- flush
-- LidCalls.findPage [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 offset ? rows fetch first ? rows only
select count(l1_0.id) from lid l1_0
-- flush
-- LidCalls.findPage [gone]
select l1_0.id,l1_0.name from lid l1_0 offset ? rows fetch first ? rows only
-- flush
-- LidCalls.findTwice [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.findTwice [loaded]
-- flush
-- LidCalls.findTwice [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.getReference [there, there empty, loaded, gone]
-- flush
-- LidCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- LidCalls.merge [new, new empty]
-- flush
insert into lid (name,id) values (?,?)
-- LidCalls.merge [same, same empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.merge [changed, changed empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
update lid set name=? where id=?
-- LidCalls.merge [loaded]
-- flush
-- LidCalls.merge [loaded changed]
-- flush
update lid set name=? where id=?
-- LidCalls.merge [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LidCalls.persist [new, new empty]
-- flush
insert into lid (name,id) values (?,?)
-- LidCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- LidCalls.persist [loaded]
-- flush
-- LidCalls.persist [loaded changed]
-- flush
update lid set name=? where id=?
-- LidCalls.remove [new, new empty]
-- flush
-- LidCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from lid where id=?
-- LidCalls.remove [gone]
-- flush
delete from lid where id=?
-- fails with StaleObjectStateException
-- LidCalls.removeByName [there, there empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.name=?
-- flush
delete from lid where id=?
-- LidCalls.removeByName [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.name=?
-- flush
-- LidCalls.save [new, new empty]
-- flush
insert into lid (name,id) values (?,?)
-- LidCalls.save [same, same empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.save [changed, changed empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
update lid set name=? where id=?
-- LidCalls.save [loaded]
-- flush
-- LidCalls.save [loaded changed]
-- flush
update lid set name=? where id=?
-- LidCalls.save [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LidCalls.saveAll [new, new empty]
-- flush
insert into lid (name,id) values (?,?)
insert into lid (name,id) values (?,?)
-- LidCalls.saveAll [same, same empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.saveAll [changed, changed empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
update lid set name=? where id=?
update lid set name=? where id=?
-- LidCalls.saveAll [loaded]
-- flush
-- LidCalls.saveAll [loaded changed]
-- flush
update lid set name=? where id=?
update lid set name=? where id=?
-- LidCalls.saveAll [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LidCalls.saveAndFlush [new, new empty]
insert into lid (name,id) values (?,?)
-- flush
-- LidCalls.saveAndFlush [same, same empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.saveAndFlush [changed, changed empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
update lid set name=? where id=?
-- flush
-- LidCalls.saveAndFlush [loaded]
-- flush
-- LidCalls.saveAndFlush [loaded changed]
update lid set name=? where id=?
-- flush
-- LidCalls.saveAndFlush [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LidCalls.saveTwice [new, new empty]
-- flush
insert into lid (name,id) values (?,?)
-- LidCalls.saveTwice [same, same empty, unread]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
-- LidCalls.saveTwice [changed, changed empty]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- flush
update lid set name=? where id=?
-- LidCalls.saveTwice [loaded]
-- flush
-- LidCalls.saveTwice [loaded changed]
-- flush
update lid set name=? where id=?
-- LidCalls.saveTwice [gone]
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from lid l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- TinCalls.count [there, there empty, gone]
select count(*) from tin t1_0
-- flush
-- TinCalls.delete [new, new empty]
-- flush
-- TinCalls.delete [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
delete from tin where id=?
-- TinCalls.delete [loaded, loaded changed]
-- flush
delete from tin where id=?
-- TinCalls.delete [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.deleteAll [there, there empty]
select t1_0.id,t1_0.name from tin t1_0
-- flush
delete from tin where id=?
delete from tin where id=?
-- TinCalls.deleteAll [gone]
select t1_0.id,t1_0.name from tin t1_0
-- flush
-- TinCalls.deleteAllById [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
delete from tin where id=?
delete from tin where id=?
-- TinCalls.deleteAllById [loaded]
-- flush
delete from tin where id=?
delete from tin where id=?
-- TinCalls.deleteAllById [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from tin t1_0 where t1_0.id in (?,?)
-- flush
-- TinCalls.deleteAllInBatch [there, there empty, gone]
delete from tin t1_0
-- flush
-- TinCalls.deleteById [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
delete from tin where id=?
-- TinCalls.deleteById [loaded]
-- flush
delete from tin where id=?
-- TinCalls.deleteById [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.deleteByName [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.name=?
-- flush
delete from tin where id=?
-- TinCalls.deleteByName [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.name=?
-- flush
-- TinCalls.deleteThese [new, new empty]
-- flush
-- TinCalls.deleteThese [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
delete from tin where id=?
delete from tin where id=?
-- TinCalls.deleteThese [loaded, loaded changed]
-- flush
delete from tin where id=?
delete from tin where id=?
-- TinCalls.deleteThese [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- TinCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from tin t1_0 where t1_0.id=? or t1_0.id=?
-- flush
-- TinCalls.deleteTheseInBatch [loaded changed]
update tin set name=? where id=?
update tin set name=? where id=?
delete from tin t1_0 where t1_0.id=? or t1_0.id=?
-- flush
-- TinCalls.dropByName [there, there empty, gone]
delete from tin t1_0 where t1_0.name=?
-- flush
-- TinCalls.existsById [there, there empty, loaded, gone]
select count(*) from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.find [there, there empty, gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.find [loaded]
-- flush
-- TinCalls.findAll [there, there empty, gone]
select t1_0.id,t1_0.name from tin t1_0
-- flush
-- TinCalls.findAllById [there, there empty, loaded, gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id in (?,?)
-- flush
-- TinCalls.findAllSorted [there, there empty, gone]
select t1_0.id,t1_0.name from tin t1_0 order by t1_0.name
-- flush
-- TinCalls.findAndDelete [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
delete from tin where id=?
-- TinCalls.findAndDelete [loaded]
-- flush
delete from tin where id=?
-- TinCalls.findAndDelete [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with NoSuchElementException
-- TinCalls.findAndSave [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
update tin set name=? where id=?
-- TinCalls.findAndSave [loaded]
-- flush
update tin set name=? where id=?
-- TinCalls.findAndSave [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with NoSuchElementException
-- TinCalls.findById [there, there empty, gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.findById [loaded]
-- flush
-- TinCalls.findPage [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 offset ? rows fetch first ? rows only
select count(t1_0.id) from tin t1_0
-- flush
-- TinCalls.findPage [gone]
select t1_0.id,t1_0.name from tin t1_0 offset ? rows fetch first ? rows only
-- flush
-- TinCalls.findTwice [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.findTwice [loaded]
-- flush
-- TinCalls.findTwice [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.getReference [there, there empty, loaded, gone]
-- flush
-- TinCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- TinCalls.merge [new, new empty]
-- flush
insert into tin (name,id) values (?,?)
-- TinCalls.merge [same, same empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.merge [changed, changed empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
update tin set name=? where id=?
-- TinCalls.merge [loaded]
-- flush
-- TinCalls.merge [loaded changed]
-- flush
update tin set name=? where id=?
-- TinCalls.merge [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with OptimisticLockException
-- TinCalls.persist [new, new empty]
-- flush
insert into tin (name,id) values (?,?)
-- TinCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- TinCalls.persist [loaded]
-- flush
-- TinCalls.persist [loaded changed]
-- flush
update tin set name=? where id=?
-- TinCalls.remove [new, new empty]
-- flush
-- TinCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from tin where id=?
-- TinCalls.remove [gone]
-- flush
delete from tin where id=?
-- fails with StaleObjectStateException
-- TinCalls.removeByName [there, there empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.name=?
-- flush
delete from tin where id=?
-- TinCalls.removeByName [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.name=?
-- flush
-- TinCalls.save [new, new empty]
-- flush
insert into tin (name,id) values (?,?)
-- TinCalls.save [same, same empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.save [changed, changed empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
update tin set name=? where id=?
-- TinCalls.save [loaded]
-- flush
-- TinCalls.save [loaded changed]
-- flush
update tin set name=? where id=?
-- TinCalls.save [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with OptimisticLockException
-- TinCalls.saveAll [new, new empty]
-- flush
insert into tin (name,id) values (?,?)
insert into tin (name,id) values (?,?)
-- TinCalls.saveAll [same, same empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.saveAll [changed, changed empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
update tin set name=? where id=?
update tin set name=? where id=?
-- TinCalls.saveAll [loaded]
-- flush
-- TinCalls.saveAll [loaded changed]
-- flush
update tin set name=? where id=?
update tin set name=? where id=?
-- TinCalls.saveAll [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with OptimisticLockException
-- TinCalls.saveAndFlush [new, new empty]
insert into tin (name,id) values (?,?)
-- flush
-- TinCalls.saveAndFlush [same, same empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.saveAndFlush [changed, changed empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
update tin set name=? where id=?
-- flush
-- TinCalls.saveAndFlush [loaded]
-- flush
-- TinCalls.saveAndFlush [loaded changed]
update tin set name=? where id=?
-- flush
-- TinCalls.saveAndFlush [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with OptimisticLockException
-- TinCalls.saveTwice [new, new empty]
-- flush
insert into tin (name,id) values (?,?)
-- TinCalls.saveTwice [same, same empty, unread]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
-- TinCalls.saveTwice [changed, changed empty]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- flush
update tin set name=? where id=?
-- TinCalls.saveTwice [loaded]
-- flush
-- TinCalls.saveTwice [loaded changed]
-- flush
update tin set name=? where id=?
-- TinCalls.saveTwice [gone]
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tin t1_0 where t1_0.id=?
-- fails with OptimisticLockException
-- ForkCalls.count [there, there empty, gone]
select count(*) from fork f1_0
-- flush
-- ForkCalls.delete [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.delete [same, same empty, changed, changed empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
-- ForkCalls.delete [loaded, loaded changed]
-- flush
delete from fork where id=?
-- ForkCalls.deleteAll [there, there empty]
select f1_0.id,f1_0.name from fork f1_0
-- flush
delete from fork where id=?
delete from fork where id=?
-- ForkCalls.deleteAll [gone]
select f1_0.id,f1_0.name from fork f1_0
-- flush
-- ForkCalls.deleteAllById [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
delete from fork where id=?
-- ForkCalls.deleteAllById [loaded]
-- flush
delete from fork where id=?
delete from fork where id=?
-- ForkCalls.deleteAllById [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from fork f1_0 where f1_0.id in (?,?)
-- flush
-- ForkCalls.deleteAllInBatch [there, there empty, gone]
delete from fork f1_0
-- flush
-- ForkCalls.deleteById [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
-- ForkCalls.deleteById [loaded]
-- flush
delete from fork where id=?
-- ForkCalls.deleteById [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.deleteByName [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.name=?
-- flush
delete from fork where id=?
-- ForkCalls.deleteByName [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.name=?
-- flush
-- ForkCalls.deleteThese [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.deleteThese [same, same empty, changed, changed empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
delete from fork where id=?
-- ForkCalls.deleteThese [loaded, loaded changed]
-- flush
delete from fork where id=?
delete from fork where id=?
-- ForkCalls.deleteTheseInBatch [new, new empty, same, same empty, changed, changed empty, loaded, gone, unread]
delete from fork f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- ForkCalls.deleteTheseInBatch [loaded changed]
update fork set name=? where id=?
update fork set name=? where id=?
delete from fork f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- ForkCalls.dropByName [there, there empty, gone]
delete from fork f1_0 where f1_0.name=?
-- flush
-- ForkCalls.existsById [there, there empty, loaded, gone]
select count(*) from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.find [there, there empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.find [loaded]
-- flush
-- ForkCalls.findAll [there, there empty, gone]
select f1_0.id,f1_0.name from fork f1_0
-- flush
-- ForkCalls.findAllById [there, there empty, loaded, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id in (?,?)
-- flush
-- ForkCalls.findAllSorted [there, there empty, gone]
select f1_0.id,f1_0.name from fork f1_0 order by f1_0.name
-- flush
-- ForkCalls.findAndDelete [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
-- ForkCalls.findAndDelete [loaded]
-- flush
delete from fork where id=?
-- ForkCalls.findAndDelete [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- fails with NoSuchElementException
-- ForkCalls.findAndSave [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
update fork set name=? where id=?
-- ForkCalls.findAndSave [loaded]
-- flush
update fork set name=? where id=?
-- ForkCalls.findAndSave [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- fails with NoSuchElementException
-- ForkCalls.findById [there, there empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.findById [loaded]
-- flush
-- ForkCalls.findPage [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 offset ? rows fetch first ? rows only
select count(f1_0.id) from fork f1_0
-- flush
-- ForkCalls.findPage [gone]
select f1_0.id,f1_0.name from fork f1_0 offset ? rows fetch first ? rows only
-- flush
-- ForkCalls.findTwice [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.findTwice [loaded]
-- flush
-- ForkCalls.findTwice [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ForkCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ForkCalls.merge [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
insert into fork (name,id) values (?,?)
-- ForkCalls.merge [same, same empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.merge [changed, changed empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
update fork set name=? where id=?
-- ForkCalls.merge [loaded]
-- flush
-- ForkCalls.merge [loaded changed]
-- flush
update fork set name=? where id=?
-- ForkCalls.persist [new, new empty, gone]
-- flush
insert into fork (name,id) values (?,?)
-- ForkCalls.persist [same, same empty, changed, changed empty, unread]
-- flush
insert into fork (name,id) values (?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ForkCalls.persist [loaded]
-- flush
-- ForkCalls.persist [loaded changed]
-- flush
update fork set name=? where id=?
-- ForkCalls.remove [new, new empty, gone]
select null,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.remove [same, same empty, changed, changed empty, unread]
select null,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
delete from fork where id=?
-- ForkCalls.remove [loaded, loaded changed]
-- flush
delete from fork where id=?
-- ForkCalls.removeByName [there, there empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.name=?
-- flush
delete from fork where id=?
-- ForkCalls.removeByName [gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.name=?
-- flush
-- ForkCalls.save [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
insert into fork (name,id) values (?,?)
-- ForkCalls.save [same, same empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.save [changed, changed empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
update fork set name=? where id=?
-- ForkCalls.save [loaded]
-- flush
-- ForkCalls.save [loaded changed]
-- flush
update fork set name=? where id=?
-- ForkCalls.saveAll [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
insert into fork (name,id) values (?,?)
insert into fork (name,id) values (?,?)
-- ForkCalls.saveAll [same, same empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.saveAll [changed, changed empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
update fork set name=? where id=?
update fork set name=? where id=?
-- ForkCalls.saveAll [loaded]
-- flush
-- ForkCalls.saveAll [loaded changed]
-- flush
update fork set name=? where id=?
update fork set name=? where id=?
-- ForkCalls.saveAndFlush [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
insert into fork (name,id) values (?,?)
-- flush
-- ForkCalls.saveAndFlush [same, same empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.saveAndFlush [changed, changed empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
update fork set name=? where id=?
-- flush
-- ForkCalls.saveAndFlush [loaded]
-- flush
-- ForkCalls.saveAndFlush [loaded changed]
update fork set name=? where id=?
-- flush
-- ForkCalls.saveTwice [new, new empty, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
insert into fork (name,id) values (?,?)
-- ForkCalls.saveTwice [same, same empty, unread]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
-- ForkCalls.saveTwice [changed, changed empty]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
update fork set name=? where id=?
-- ForkCalls.saveTwice [loaded]
-- flush
-- ForkCalls.saveTwice [loaded changed]
-- flush
update fork set name=? where id=?
-- SpoonCalls.count [there, there empty, gone]
select count(*) from spoon s1_0
-- flush
-- SpoonCalls.delete [new, new empty]
-- flush
-- SpoonCalls.delete [same, same empty, changed, changed empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.delete [loaded, loaded changed]
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.delete [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.deleteAll [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0
-- flush
delete from spoon where id=? and version=?
delete from spoon where id=? and version=?
-- SpoonCalls.deleteAll [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0
-- flush
-- SpoonCalls.deleteAllById [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
delete from spoon where id=? and version=?
delete from spoon where id=? and version=?
-- SpoonCalls.deleteAllById [loaded]
-- flush
delete from spoon where id=? and version=?
delete from spoon where id=? and version=?
-- SpoonCalls.deleteAllById [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from spoon s1_0 where s1_0.id in (?,?)
-- flush
-- SpoonCalls.deleteAllInBatch [there, there empty, gone]
delete from spoon s1_0
-- flush
-- SpoonCalls.deleteById [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.deleteById [loaded]
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.deleteById [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.deleteByName [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.name=?
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.deleteByName [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.name=?
-- flush
-- SpoonCalls.deleteThese [new, new empty]
-- flush
-- SpoonCalls.deleteThese [same, same empty, changed, changed empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
delete from spoon where id=? and version=?
delete from spoon where id=? and version=?
-- SpoonCalls.deleteThese [loaded, loaded changed]
-- flush
delete from spoon where id=? and version=?
delete from spoon where id=? and version=?
-- SpoonCalls.deleteThese [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- SpoonCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from spoon s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- SpoonCalls.deleteTheseInBatch [loaded changed]
update spoon set name=?,version=? where id=? and version=?
update spoon set name=?,version=? where id=? and version=?
delete from spoon s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- SpoonCalls.dropByName [there, there empty, gone]
delete from spoon s1_0 where s1_0.name=?
-- flush
-- SpoonCalls.existsById [there, there empty, loaded, gone]
select count(*) from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.find [there, there empty, gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.find [loaded]
-- flush
-- SpoonCalls.findAll [there, there empty, gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0
-- flush
-- SpoonCalls.findAllById [there, there empty, loaded, gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id in (?,?)
-- flush
-- SpoonCalls.findAllSorted [there, there empty, gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 order by s1_0.name
-- flush
-- SpoonCalls.findAndDelete [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.findAndDelete [loaded]
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.findAndDelete [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- SpoonCalls.findAndSave [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.findAndSave [loaded]
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.findAndSave [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- SpoonCalls.findById [there, there empty, gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.findById [loaded]
-- flush
-- SpoonCalls.findPage [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 offset ? rows fetch first ? rows only
select count(s1_0.id) from spoon s1_0
-- flush
-- SpoonCalls.findPage [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 offset ? rows fetch first ? rows only
-- flush
-- SpoonCalls.findTwice [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.findTwice [loaded]
-- flush
-- SpoonCalls.findTwice [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.getReference [there, there empty, loaded, gone]
-- flush
-- SpoonCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- SpoonCalls.merge [new, new empty]
-- flush
insert into spoon (name,version,id) values (?,?,?)
-- SpoonCalls.merge [same, same empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.merge [changed, changed empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.merge [loaded]
-- flush
-- SpoonCalls.merge [loaded changed]
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.merge [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- SpoonCalls.persist [new, new empty]
-- flush
insert into spoon (name,version,id) values (?,?,?)
-- SpoonCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- SpoonCalls.persist [loaded]
-- flush
-- SpoonCalls.persist [loaded changed]
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.remove [new, new empty]
-- flush
-- SpoonCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.remove [gone]
-- flush
delete from spoon where id=? and version=?
-- fails with StaleObjectStateException
-- SpoonCalls.removeByName [there, there empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.name=?
-- flush
delete from spoon where id=? and version=?
-- SpoonCalls.removeByName [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.name=?
-- flush
-- SpoonCalls.save [new, new empty]
-- flush
insert into spoon (name,version,id) values (?,?,?)
-- SpoonCalls.save [same, same empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.save [changed, changed empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.save [loaded]
-- flush
-- SpoonCalls.save [loaded changed]
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.save [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- SpoonCalls.saveAll [new, new empty]
-- flush
insert into spoon (name,version,id) values (?,?,?)
insert into spoon (name,version,id) values (?,?,?)
-- SpoonCalls.saveAll [same, same empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.saveAll [changed, changed empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
update spoon set name=?,version=? where id=? and version=?
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.saveAll [loaded]
-- flush
-- SpoonCalls.saveAll [loaded changed]
-- flush
update spoon set name=?,version=? where id=? and version=?
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.saveAll [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- SpoonCalls.saveAndFlush [new, new empty]
insert into spoon (name,version,id) values (?,?,?)
-- flush
-- SpoonCalls.saveAndFlush [same, same empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.saveAndFlush [changed, changed empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
update spoon set name=?,version=? where id=? and version=?
-- flush
-- SpoonCalls.saveAndFlush [loaded]
-- flush
-- SpoonCalls.saveAndFlush [loaded changed]
update spoon set name=?,version=? where id=? and version=?
-- flush
-- SpoonCalls.saveAndFlush [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- SpoonCalls.saveTwice [new, new empty]
-- flush
insert into spoon (name,version,id) values (?,?,?)
-- SpoonCalls.saveTwice [same, same empty, unread]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
-- SpoonCalls.saveTwice [changed, changed empty]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.saveTwice [loaded]
-- flush
-- SpoonCalls.saveTwice [loaded changed]
-- flush
update spoon set name=?,version=? where id=? and version=?
-- SpoonCalls.saveTwice [gone]
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
select s1_0.id,s1_0.name,s1_0.version from spoon s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- PlateCalls.count [there, there empty, gone]
select count(*) from plate p1_0
-- flush
-- PlateCalls.delete [new, new empty]
-- flush
-- PlateCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
delete from plate where id=? and version=?
-- PlateCalls.delete [loaded, loaded changed]
-- flush
delete from plate where id=? and version=?
-- PlateCalls.delete [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.deleteAll [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0
-- flush
delete from plate where id=? and version=?
delete from plate where id=? and version=?
-- PlateCalls.deleteAll [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0
-- flush
-- PlateCalls.deleteAllById [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
delete from plate where id=? and version=?
delete from plate where id=? and version=?
-- PlateCalls.deleteAllById [loaded]
-- flush
delete from plate where id=? and version=?
delete from plate where id=? and version=?
-- PlateCalls.deleteAllById [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from plate p1_0 where p1_0.id in (?,?)
-- flush
-- PlateCalls.deleteAllInBatch [there, there empty, gone]
delete from plate p1_0
-- flush
-- PlateCalls.deleteById [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
delete from plate where id=? and version=?
-- PlateCalls.deleteById [loaded]
-- flush
delete from plate where id=? and version=?
-- PlateCalls.deleteById [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.deleteByName [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.name=?
-- flush
delete from plate where id=? and version=?
-- PlateCalls.deleteByName [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.name=?
-- flush
-- PlateCalls.deleteThese [new, new empty]
-- flush
-- PlateCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
delete from plate where id=? and version=?
delete from plate where id=? and version=?
-- PlateCalls.deleteThese [loaded, loaded changed]
-- flush
delete from plate where id=? and version=?
delete from plate where id=? and version=?
-- PlateCalls.deleteThese [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- PlateCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from plate p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PlateCalls.deleteTheseInBatch [loaded changed]
update plate set name=?,version=? where id=? and version=?
update plate set name=?,version=? where id=? and version=?
delete from plate p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PlateCalls.dropByName [there, there empty, gone]
delete from plate p1_0 where p1_0.name=?
-- flush
-- PlateCalls.existsById [there, there empty, loaded, gone]
select count(*) from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.find [there, there empty, gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.find [loaded]
-- flush
-- PlateCalls.findAll [there, there empty, gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0
-- flush
-- PlateCalls.findAllById [there, there empty, loaded, gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id in (?,?)
-- flush
-- PlateCalls.findAllSorted [there, there empty, gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 order by p1_0.name
-- flush
-- PlateCalls.findAndDelete [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
delete from plate where id=? and version=?
-- PlateCalls.findAndDelete [loaded]
-- flush
delete from plate where id=? and version=?
-- PlateCalls.findAndDelete [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PlateCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.findAndSave [loaded]
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.findAndSave [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- PlateCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.findById [loaded]
-- flush
-- PlateCalls.findPage [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 offset ? rows fetch first ? rows only
select count(p1_0.id) from plate p1_0
-- flush
-- PlateCalls.findPage [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 offset ? rows fetch first ? rows only
-- flush
-- PlateCalls.findTwice [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.findTwice [loaded]
-- flush
-- PlateCalls.findTwice [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PlateCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PlateCalls.merge [new, new empty]
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.merge [same, same empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.merge [changed, changed empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.merge [loaded]
-- flush
-- PlateCalls.merge [loaded changed]
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.merge [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PlateCalls.persist [new, new empty]
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- PlateCalls.persist [loaded]
-- flush
-- PlateCalls.persist [loaded changed]
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.remove [new, new empty]
-- flush
-- PlateCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from plate where id=? and version=?
-- PlateCalls.remove [gone]
-- flush
delete from plate where id=? and version=?
-- fails with StaleObjectStateException
-- PlateCalls.removeByName [there, there empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.name=?
-- flush
delete from plate where id=? and version=?
-- PlateCalls.removeByName [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.name=?
-- flush
-- PlateCalls.save [new, new empty]
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.save [same, same empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.save [changed, changed empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.save [loaded]
-- flush
-- PlateCalls.save [loaded changed]
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.save [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PlateCalls.saveAll [new, new empty]
insert into plate (name,version) values (?,?)
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.saveAll [same, same empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.saveAll [changed, changed empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
update plate set name=?,version=? where id=? and version=?
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.saveAll [loaded]
-- flush
-- PlateCalls.saveAll [loaded changed]
-- flush
update plate set name=?,version=? where id=? and version=?
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.saveAll [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PlateCalls.saveAndFlush [new, new empty]
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.saveAndFlush [changed, changed empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
update plate set name=?,version=? where id=? and version=?
-- flush
-- PlateCalls.saveAndFlush [loaded]
-- flush
-- PlateCalls.saveAndFlush [loaded changed]
update plate set name=?,version=? where id=? and version=?
-- flush
-- PlateCalls.saveAndFlush [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- PlateCalls.saveTwice [new, new empty]
insert into plate (name,version) values (?,?)
-- flush
-- PlateCalls.saveTwice [same, same empty, unread]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
-- PlateCalls.saveTwice [changed, changed empty]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.saveTwice [loaded]
-- flush
-- PlateCalls.saveTwice [loaded changed]
-- flush
update plate set name=?,version=? where id=? and version=?
-- PlateCalls.saveTwice [gone]
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
select p1_0.id,p1_0.name,p1_0.version from plate p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- KnifeCalls.count [there, there empty, gone]
select count(*) from knife k1_0
-- flush
-- KnifeCalls.delete [new, new empty]
-- flush
-- KnifeCalls.delete [same, same empty, changed, changed empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
delete from knife where id=?
-- KnifeCalls.delete [loaded, loaded changed]
-- flush
delete from knife where id=?
-- KnifeCalls.delete [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.deleteAll [there, there empty]
select k1_0.id,k1_0.name from knife k1_0
-- flush
delete from knife where id=?
delete from knife where id=?
-- KnifeCalls.deleteAll [gone]
select k1_0.id,k1_0.name from knife k1_0
-- flush
-- KnifeCalls.deleteAllById [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
delete from knife where id=?
delete from knife where id=?
-- KnifeCalls.deleteAllById [loaded]
-- flush
delete from knife where id=?
delete from knife where id=?
-- KnifeCalls.deleteAllById [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from knife k1_0 where k1_0.id in (?,?)
-- flush
-- KnifeCalls.deleteAllInBatch [there, there empty, gone]
delete from knife k1_0
-- flush
-- KnifeCalls.deleteById [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
delete from knife where id=?
-- KnifeCalls.deleteById [loaded]
-- flush
delete from knife where id=?
-- KnifeCalls.deleteById [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.deleteByName [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.name=?
-- flush
delete from knife where id=?
-- KnifeCalls.deleteByName [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.name=?
-- flush
-- KnifeCalls.deleteThese [new, new empty]
-- flush
-- KnifeCalls.deleteThese [same, same empty, changed, changed empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
delete from knife where id=?
delete from knife where id=?
-- KnifeCalls.deleteThese [loaded, loaded changed]
-- flush
delete from knife where id=?
delete from knife where id=?
-- KnifeCalls.deleteThese [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- KnifeCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from knife k1_0 where k1_0.id=? or k1_0.id=?
-- flush
-- KnifeCalls.deleteTheseInBatch [loaded changed]
update knife set name=? where id=?
update knife set name=? where id=?
delete from knife k1_0 where k1_0.id=? or k1_0.id=?
-- flush
-- KnifeCalls.dropByName [there, there empty, gone]
delete from knife k1_0 where k1_0.name=?
-- flush
-- KnifeCalls.existsById [there, there empty, loaded, gone]
select count(*) from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.find [there, there empty, gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.find [loaded]
-- flush
-- KnifeCalls.findAll [there, there empty, gone]
select k1_0.id,k1_0.name from knife k1_0
-- flush
-- KnifeCalls.findAllById [there, there empty, loaded, gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id in (?,?)
-- flush
-- KnifeCalls.findAllSorted [there, there empty, gone]
select k1_0.id,k1_0.name from knife k1_0 order by k1_0.name
-- flush
-- KnifeCalls.findAndDelete [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
delete from knife where id=?
-- KnifeCalls.findAndDelete [loaded]
-- flush
delete from knife where id=?
-- KnifeCalls.findAndDelete [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with NoSuchElementException
-- KnifeCalls.findAndSave [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
update knife set name=? where id=?
-- KnifeCalls.findAndSave [loaded]
-- flush
update knife set name=? where id=?
-- KnifeCalls.findAndSave [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with NoSuchElementException
-- KnifeCalls.findById [there, there empty, gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.findById [loaded]
-- flush
-- KnifeCalls.findPage [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 offset ? rows fetch first ? rows only
select count(k1_0.id) from knife k1_0
-- flush
-- KnifeCalls.findPage [gone]
select k1_0.id,k1_0.name from knife k1_0 offset ? rows fetch first ? rows only
-- flush
-- KnifeCalls.findTwice [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.findTwice [loaded]
-- flush
-- KnifeCalls.findTwice [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.getReference [there, there empty, loaded, gone]
-- flush
-- KnifeCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- KnifeCalls.merge [new, new empty]
insert into knife (name) values (?)
-- flush
-- KnifeCalls.merge [same, same empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.merge [changed, changed empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
update knife set name=? where id=?
-- KnifeCalls.merge [loaded]
-- flush
-- KnifeCalls.merge [loaded changed]
-- flush
update knife set name=? where id=?
-- KnifeCalls.merge [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KnifeCalls.persist [new, new empty]
insert into knife (name) values (?)
-- flush
-- KnifeCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- KnifeCalls.persist [loaded]
-- flush
-- KnifeCalls.persist [loaded changed]
-- flush
update knife set name=? where id=?
-- KnifeCalls.remove [new, new empty]
-- flush
-- KnifeCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from knife where id=?
-- KnifeCalls.remove [gone]
-- flush
delete from knife where id=?
-- fails with StaleObjectStateException
-- KnifeCalls.removeByName [there, there empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.name=?
-- flush
delete from knife where id=?
-- KnifeCalls.removeByName [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.name=?
-- flush
-- KnifeCalls.save [new, new empty]
insert into knife (name) values (?)
-- flush
-- KnifeCalls.save [same, same empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.save [changed, changed empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
update knife set name=? where id=?
-- KnifeCalls.save [loaded]
-- flush
-- KnifeCalls.save [loaded changed]
-- flush
update knife set name=? where id=?
-- KnifeCalls.save [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KnifeCalls.saveAll [new, new empty]
insert into knife (name) values (?)
insert into knife (name) values (?)
-- flush
-- KnifeCalls.saveAll [same, same empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.saveAll [changed, changed empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
update knife set name=? where id=?
update knife set name=? where id=?
-- KnifeCalls.saveAll [loaded]
-- flush
-- KnifeCalls.saveAll [loaded changed]
-- flush
update knife set name=? where id=?
update knife set name=? where id=?
-- KnifeCalls.saveAll [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KnifeCalls.saveAndFlush [new, new empty]
insert into knife (name) values (?)
-- flush
-- KnifeCalls.saveAndFlush [same, same empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.saveAndFlush [changed, changed empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
update knife set name=? where id=?
-- flush
-- KnifeCalls.saveAndFlush [loaded]
-- flush
-- KnifeCalls.saveAndFlush [loaded changed]
update knife set name=? where id=?
-- flush
-- KnifeCalls.saveAndFlush [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KnifeCalls.saveTwice [new, new empty]
insert into knife (name) values (?)
-- flush
-- KnifeCalls.saveTwice [same, same empty, unread]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
-- KnifeCalls.saveTwice [changed, changed empty]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- flush
update knife set name=? where id=?
-- KnifeCalls.saveTwice [loaded]
-- flush
-- KnifeCalls.saveTwice [loaded changed]
-- flush
update knife set name=? where id=?
-- KnifeCalls.saveTwice [gone]
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
select k1_0.id,k1_0.name from knife k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- TrayCalls.count [there, there empty, gone]
select count(*) from tray t1_0
-- flush
-- TrayCalls.delete [new, new empty]
-- flush
-- TrayCalls.delete [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
-- TrayCalls.delete [loaded, loaded changed]
-- flush
delete from tray where id=?
-- TrayCalls.delete [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.deleteAll [there, there empty]
select t1_0.id,t1_0.name from tray t1_0
-- flush
delete from tray where id=?
delete from tray where id=?
-- TrayCalls.deleteAll [gone]
select t1_0.id,t1_0.name from tray t1_0
-- flush
-- TrayCalls.deleteAllById [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
delete from tray where id=?
-- TrayCalls.deleteAllById [loaded]
-- flush
delete from tray where id=?
delete from tray where id=?
-- TrayCalls.deleteAllById [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from tray t1_0 where t1_0.id in (?,?)
-- flush
-- TrayCalls.deleteAllInBatch [there, there empty, gone]
delete from tray t1_0
-- flush
-- TrayCalls.deleteById [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
-- TrayCalls.deleteById [loaded]
-- flush
delete from tray where id=?
-- TrayCalls.deleteById [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.deleteByName [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.name=?
-- flush
delete from tray where id=?
-- TrayCalls.deleteByName [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.name=?
-- flush
-- TrayCalls.deleteThese [new, new empty]
-- flush
-- TrayCalls.deleteThese [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
delete from tray where id=?
-- TrayCalls.deleteThese [loaded, loaded changed]
-- flush
delete from tray where id=?
delete from tray where id=?
-- TrayCalls.deleteThese [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.deleteTheseInBatch [new, new empty, same, same empty, changed, changed empty, loaded, gone, unread]
delete from tray t1_0 where t1_0.id=? or t1_0.id=?
-- flush
-- TrayCalls.deleteTheseInBatch [loaded changed]
update tray set name=? where id=?
update tray set name=? where id=?
delete from tray t1_0 where t1_0.id=? or t1_0.id=?
-- flush
-- TrayCalls.dropByName [there, there empty, gone]
delete from tray t1_0 where t1_0.name=?
-- flush
-- TrayCalls.existsById [there, there empty, loaded, gone]
select count(*) from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.find [there, there empty, gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.find [loaded]
-- flush
-- TrayCalls.findAll [there, there empty, gone]
select t1_0.id,t1_0.name from tray t1_0
-- flush
-- TrayCalls.findAllById [there, there empty, loaded, gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id in (?,?)
-- flush
-- TrayCalls.findAllSorted [there, there empty, gone]
select t1_0.id,t1_0.name from tray t1_0 order by t1_0.name
-- flush
-- TrayCalls.findAndDelete [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
-- TrayCalls.findAndDelete [loaded]
-- flush
delete from tray where id=?
-- TrayCalls.findAndDelete [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- fails with NoSuchElementException
-- TrayCalls.findAndSave [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
update tray set name=? where id=?
-- TrayCalls.findAndSave [loaded]
-- flush
update tray set name=? where id=?
-- TrayCalls.findAndSave [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- fails with NoSuchElementException
-- TrayCalls.findById [there, there empty, gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.findById [loaded]
-- flush
-- TrayCalls.findPage [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 offset ? rows fetch first ? rows only
select count(t1_0.id) from tray t1_0
-- flush
-- TrayCalls.findPage [gone]
select t1_0.id,t1_0.name from tray t1_0 offset ? rows fetch first ? rows only
-- flush
-- TrayCalls.findTwice [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.findTwice [loaded]
-- flush
-- TrayCalls.findTwice [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.getReference [there, there empty, loaded, gone]
-- flush
-- TrayCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- TrayCalls.merge [new, new empty, gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
insert into tray (name,id) values (?,?)
-- TrayCalls.merge [same, same empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.merge [changed, changed empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
update tray set name=? where id=?
-- TrayCalls.merge [loaded]
-- flush
-- TrayCalls.merge [loaded changed]
-- flush
update tray set name=? where id=?
-- TrayCalls.persist [new, new empty, gone]
-- flush
insert into tray (name,id) values (?,?)
-- TrayCalls.persist [same, same empty, changed, changed empty, unread]
-- flush
insert into tray (name,id) values (?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- TrayCalls.persist [loaded]
-- flush
-- TrayCalls.persist [loaded changed]
-- flush
update tray set name=? where id=?
-- TrayCalls.remove [new, new empty, gone]
select null,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.remove [same, same empty, changed, changed empty, unread]
select null,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
delete from tray where id=?
-- TrayCalls.remove [loaded, loaded changed]
-- flush
delete from tray where id=?
-- TrayCalls.removeByName [there, there empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.name=?
-- flush
delete from tray where id=?
-- TrayCalls.removeByName [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.name=?
-- flush
-- TrayCalls.save [new, new empty]
-- flush
insert into tray (name,id) values (?,?)
-- TrayCalls.save [same, same empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.save [changed, changed empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
update tray set name=? where id=?
-- TrayCalls.save [loaded]
-- flush
-- TrayCalls.save [loaded changed]
-- flush
update tray set name=? where id=?
-- TrayCalls.save [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
insert into tray (name,id) values (?,?)
-- TrayCalls.saveAll [new, new empty]
-- flush
insert into tray (name,id) values (?,?)
insert into tray (name,id) values (?,?)
-- TrayCalls.saveAll [same, same empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.saveAll [changed, changed empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
update tray set name=? where id=?
update tray set name=? where id=?
-- TrayCalls.saveAll [loaded]
-- flush
-- TrayCalls.saveAll [loaded changed]
-- flush
update tray set name=? where id=?
update tray set name=? where id=?
-- TrayCalls.saveAll [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
insert into tray (name,id) values (?,?)
insert into tray (name,id) values (?,?)
-- TrayCalls.saveAndFlush [new, new empty]
insert into tray (name,id) values (?,?)
-- flush
-- TrayCalls.saveAndFlush [same, same empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.saveAndFlush [changed, changed empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
update tray set name=? where id=?
-- flush
-- TrayCalls.saveAndFlush [loaded]
-- flush
-- TrayCalls.saveAndFlush [loaded changed]
update tray set name=? where id=?
-- flush
-- TrayCalls.saveAndFlush [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
insert into tray (name,id) values (?,?)
-- flush
-- TrayCalls.saveTwice [new, new empty]
-- flush
insert into tray (name,id) values (?,?)
-- TrayCalls.saveTwice [same, same empty, unread]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
-- TrayCalls.saveTwice [changed, changed empty]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
update tray set name=? where id=?
-- TrayCalls.saveTwice [loaded]
-- flush
-- TrayCalls.saveTwice [loaded changed]
-- flush
update tray set name=? where id=?
-- TrayCalls.saveTwice [gone]
select t1_0.id,t1_0.name from tray t1_0 where t1_0.id=?
-- flush
insert into tray (name,id) values (?,?)
-- DishCalls.count [there, there empty, gone]
select count(*) from dish d1_0
-- flush
-- DishCalls.delete [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.delete [same, same empty, changed, changed empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
delete from dish where code=? and shop=?
-- DishCalls.delete [loaded, loaded changed]
-- flush
delete from dish where code=? and shop=?
-- DishCalls.deleteAll [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0
-- flush
delete from dish where code=? and shop=?
delete from dish where code=? and shop=?
-- DishCalls.deleteAll [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0
-- flush
-- DishCalls.deleteAllById [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
delete from dish where code=? and shop=?
delete from dish where code=? and shop=?
-- DishCalls.deleteAllById [loaded]
-- flush
delete from dish where code=? and shop=?
delete from dish where code=? and shop=?
-- DishCalls.deleteAllById [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?),(?,?))
-- flush
-- DishCalls.deleteAllInBatch [there, there empty, gone]
delete from dish d1_0
-- flush
-- DishCalls.deleteById [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
delete from dish where code=? and shop=?
-- DishCalls.deleteById [loaded]
-- flush
delete from dish where code=? and shop=?
-- DishCalls.deleteById [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.deleteByName [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where d1_0.name=?
-- flush
delete from dish where code=? and shop=?
-- DishCalls.deleteByName [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where d1_0.name=?
-- flush
-- DishCalls.deleteThese [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.deleteThese [same, same empty, changed, changed empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
delete from dish where code=? and shop=?
delete from dish where code=? and shop=?
-- DishCalls.deleteThese [loaded, loaded changed]
-- flush
delete from dish where code=? and shop=?
delete from dish where code=? and shop=?
-- DishCalls.deleteTheseInBatch [new, new empty, same, same empty, changed, changed empty, loaded, gone, unread]
delete from dish d1_0 where (d1_0.code,d1_0.shop)=(?,?) or (d1_0.code,d1_0.shop)=(?,?)
-- flush
-- DishCalls.deleteTheseInBatch [loaded changed]
update dish set name=? where code=? and shop=?
update dish set name=? where code=? and shop=?
delete from dish d1_0 where (d1_0.code,d1_0.shop)=(?,?) or (d1_0.code,d1_0.shop)=(?,?)
-- flush
-- DishCalls.dropByName [there, there empty, gone]
delete from dish d1_0 where d1_0.name=?
-- flush
-- DishCalls.existsById [there, there empty, loaded, gone]
select count(*) from dish d1_0 where (d1_0.code,d1_0.shop)=(?,?)
-- flush
-- DishCalls.find [there, there empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.find [loaded]
-- flush
-- DishCalls.findAll [there, there empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0
-- flush
-- DishCalls.findAllById [there, there empty, loaded, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?),(?,?))
-- flush
-- DishCalls.findAllSorted [there, there empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 order by d1_0.name
-- flush
-- DishCalls.findAndDelete [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
delete from dish where code=? and shop=?
-- DishCalls.findAndDelete [loaded]
-- flush
delete from dish where code=? and shop=?
-- DishCalls.findAndDelete [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- fails with NoSuchElementException
-- DishCalls.findAndSave [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.findAndSave [loaded]
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.findAndSave [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- fails with NoSuchElementException
-- DishCalls.findById [there, there empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.findById [loaded]
-- flush
-- DishCalls.findPage [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 offset ? rows fetch first ? rows only
select count(*) from dish d1_0
-- flush
-- DishCalls.findPage [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 offset ? rows fetch first ? rows only
-- flush
-- DishCalls.findTwice [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.findTwice [loaded]
-- flush
-- DishCalls.findTwice [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.getReference [there, there empty, loaded, gone]
-- flush
-- DishCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- DishCalls.merge [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
insert into dish (name,code,shop) values (?,?,?)
-- DishCalls.merge [same, same empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.merge [changed, changed empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.merge [loaded]
-- flush
-- DishCalls.merge [loaded changed]
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.persist [new, new empty, gone]
-- flush
insert into dish (name,code,shop) values (?,?,?)
-- DishCalls.persist [same, same empty, changed, changed empty, unread]
-- flush
insert into dish (name,code,shop) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- DishCalls.persist [loaded]
-- flush
-- DishCalls.persist [loaded changed]
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.remove [new, new empty, gone]
select null,d1_0.name from dish d1_0 where d1_0.code=? and d1_0.shop=?
-- flush
-- DishCalls.remove [same, same empty, changed, changed empty, unread]
select null,d1_0.name from dish d1_0 where d1_0.code=? and d1_0.shop=?
-- flush
delete from dish where code=? and shop=?
-- DishCalls.remove [loaded, loaded changed]
-- flush
delete from dish where code=? and shop=?
-- DishCalls.removeByName [there, there empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where d1_0.name=?
-- flush
delete from dish where code=? and shop=?
-- DishCalls.removeByName [gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where d1_0.name=?
-- flush
-- DishCalls.save [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
insert into dish (name,code,shop) values (?,?,?)
-- DishCalls.save [same, same empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.save [changed, changed empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.save [loaded]
-- flush
-- DishCalls.save [loaded changed]
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.saveAll [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
insert into dish (name,code,shop) values (?,?,?)
insert into dish (name,code,shop) values (?,?,?)
-- DishCalls.saveAll [same, same empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.saveAll [changed, changed empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
update dish set name=? where code=? and shop=?
update dish set name=? where code=? and shop=?
-- DishCalls.saveAll [loaded]
-- flush
-- DishCalls.saveAll [loaded changed]
-- flush
update dish set name=? where code=? and shop=?
update dish set name=? where code=? and shop=?
-- DishCalls.saveAndFlush [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
insert into dish (name,code,shop) values (?,?,?)
-- flush
-- DishCalls.saveAndFlush [same, same empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.saveAndFlush [changed, changed empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
update dish set name=? where code=? and shop=?
-- flush
-- DishCalls.saveAndFlush [loaded]
-- flush
-- DishCalls.saveAndFlush [loaded changed]
update dish set name=? where code=? and shop=?
-- flush
-- DishCalls.saveTwice [new, new empty, gone]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
insert into dish (name,code,shop) values (?,?,?)
-- DishCalls.saveTwice [same, same empty, unread]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
-- DishCalls.saveTwice [changed, changed empty]
select d1_0.code,d1_0.shop,d1_0.name from dish d1_0 where (d1_0.code,d1_0.shop) in ((?,?))
-- flush
update dish set name=? where code=? and shop=?
-- DishCalls.saveTwice [loaded]
-- flush
-- DishCalls.saveTwice [loaded changed]
-- flush
update dish set name=? where code=? and shop=?
-- WokCalls.count [there, there empty, gone]
select count(*) from wok w1_0
-- flush
-- WokCalls.delete [new, new empty]
-- flush
-- WokCalls.delete [same, same empty, changed, changed empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
delete from wok where id=?
-- WokCalls.delete [loaded, loaded changed]
-- flush
delete from wok where id=?
-- WokCalls.delete [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.deleteAll [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0
-- flush
delete from wok where id=?
delete from wok where id=?
-- WokCalls.deleteAll [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0
-- flush
-- WokCalls.deleteAllById [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
delete from wok where id=?
delete from wok where id=?
-- WokCalls.deleteAllById [loaded]
-- flush
delete from wok where id=?
delete from wok where id=?
-- WokCalls.deleteAllById [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from wok w1_0 where w1_0.id in (?,?)
-- flush
-- WokCalls.deleteAllInBatch [there, there empty, gone]
delete from wok w1_0
-- flush
-- WokCalls.deleteById [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
delete from wok where id=?
-- WokCalls.deleteById [loaded]
-- flush
delete from wok where id=?
-- WokCalls.deleteById [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.deleteByName [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.name=?
-- flush
delete from wok where id=?
-- WokCalls.deleteByName [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.name=?
-- flush
-- WokCalls.deleteThese [new, new empty]
-- flush
-- WokCalls.deleteThese [same, same empty, changed, changed empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
delete from wok where id=?
delete from wok where id=?
-- WokCalls.deleteThese [loaded, loaded changed]
-- flush
delete from wok where id=?
delete from wok where id=?
-- WokCalls.deleteThese [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- WokCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from wok w1_0 where w1_0.id=? or w1_0.id=?
-- flush
-- WokCalls.deleteTheseInBatch [loaded changed]
update wok set name=? where id=?
update wok set name=? where id=?
delete from wok w1_0 where w1_0.id=? or w1_0.id=?
-- flush
-- WokCalls.dropByName [there, there empty, gone]
delete from wok w1_0 where w1_0.name=?
-- flush
-- WokCalls.existsById [there, there empty, loaded, gone]
select count(*) from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.find [there, there empty, gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.find [loaded]
-- flush
-- WokCalls.findAll [there, there empty, gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0
-- flush
-- WokCalls.findAllById [there, there empty, loaded, gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id in (?,?)
-- flush
-- WokCalls.findAllSorted [there, there empty, gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 order by w1_0.name
-- flush
-- WokCalls.findAndDelete [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
delete from wok where id=?
-- WokCalls.findAndDelete [loaded]
-- flush
delete from wok where id=?
-- WokCalls.findAndDelete [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with NoSuchElementException
-- WokCalls.findAndSave [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
update wok set name=? where id=?
-- WokCalls.findAndSave [loaded]
-- flush
update wok set name=? where id=?
-- WokCalls.findAndSave [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with NoSuchElementException
-- WokCalls.findById [there, there empty, gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.findById [loaded]
-- flush
-- WokCalls.findPage [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 offset ? rows fetch first ? rows only
select count(w1_0.id) from wok w1_0
-- flush
-- WokCalls.findPage [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 offset ? rows fetch first ? rows only
-- flush
-- WokCalls.findTwice [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.findTwice [loaded]
-- flush
-- WokCalls.findTwice [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.getReference [there, there empty, loaded, gone]
-- flush
-- WokCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- WokCalls.merge [new]
insert into wok (price) values (?)
-- flush
-- WokCalls.merge [new empty]
insert into wok default values
-- flush
-- WokCalls.merge [same, same empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.merge [changed, changed empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
update wok set name=? where id=?
-- WokCalls.merge [loaded]
-- flush
-- WokCalls.merge [loaded changed]
-- flush
update wok set name=? where id=?
-- WokCalls.merge [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WokCalls.persist [new]
insert into wok (price) values (?)
-- flush
-- WokCalls.persist [new empty]
insert into wok default values
-- flush
-- WokCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- WokCalls.persist [loaded]
-- flush
-- WokCalls.persist [loaded changed]
-- flush
update wok set name=? where id=?
-- WokCalls.remove [new, new empty]
-- flush
-- WokCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from wok where id=?
-- WokCalls.remove [gone]
-- flush
delete from wok where id=?
-- fails with StaleObjectStateException
-- WokCalls.removeByName [there, there empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.name=?
-- flush
delete from wok where id=?
-- WokCalls.removeByName [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.name=?
-- flush
-- WokCalls.save [new]
insert into wok (price) values (?)
-- flush
-- WokCalls.save [new empty]
insert into wok default values
-- flush
-- WokCalls.save [same, same empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.save [changed, changed empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
update wok set name=? where id=?
-- WokCalls.save [loaded]
-- flush
-- WokCalls.save [loaded changed]
-- flush
update wok set name=? where id=?
-- WokCalls.save [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WokCalls.saveAll [new]
insert into wok (price) values (?)
insert into wok (price) values (?)
-- flush
-- WokCalls.saveAll [new empty]
insert into wok default values
insert into wok default values
-- flush
-- WokCalls.saveAll [same, same empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.saveAll [changed, changed empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
update wok set name=? where id=?
update wok set name=? where id=?
-- WokCalls.saveAll [loaded]
-- flush
-- WokCalls.saveAll [loaded changed]
-- flush
update wok set name=? where id=?
update wok set name=? where id=?
-- WokCalls.saveAll [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WokCalls.saveAndFlush [new]
insert into wok (price) values (?)
-- flush
-- WokCalls.saveAndFlush [new empty]
insert into wok default values
-- flush
-- WokCalls.saveAndFlush [same, same empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.saveAndFlush [changed, changed empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
update wok set name=? where id=?
-- flush
-- WokCalls.saveAndFlush [loaded]
-- flush
-- WokCalls.saveAndFlush [loaded changed]
update wok set name=? where id=?
-- flush
-- WokCalls.saveAndFlush [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WokCalls.saveTwice [new]
insert into wok (price) values (?)
-- flush
-- WokCalls.saveTwice [new empty]
insert into wok default values
-- flush
-- WokCalls.saveTwice [same, same empty, unread]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
-- WokCalls.saveTwice [changed, changed empty]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- flush
update wok set name=? where id=?
-- WokCalls.saveTwice [loaded]
-- flush
-- WokCalls.saveTwice [loaded changed]
-- flush
update wok set name=? where id=?
-- WokCalls.saveTwice [gone]
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
select w1_0.id,w1_0.name,w1_0.price from wok w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- KettleCalls.count [there, there empty, gone]
select count(*) from kettle k1_0
-- flush
-- KettleCalls.delete [new, new empty]
-- flush
-- KettleCalls.delete [same, same empty, changed, changed empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
delete from kettle where id=?
-- KettleCalls.delete [loaded, loaded changed]
-- flush
delete from kettle where id=?
-- KettleCalls.delete [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.deleteAll [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0
-- flush
delete from kettle where id=?
delete from kettle where id=?
-- KettleCalls.deleteAll [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0
-- flush
-- KettleCalls.deleteAllById [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
delete from kettle where id=?
delete from kettle where id=?
-- KettleCalls.deleteAllById [loaded]
-- flush
delete from kettle where id=?
delete from kettle where id=?
-- KettleCalls.deleteAllById [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from kettle k1_0 where k1_0.id in (?,?)
-- flush
-- KettleCalls.deleteAllInBatch [there, there empty, gone]
delete from kettle k1_0
-- flush
-- KettleCalls.deleteById [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
delete from kettle where id=?
-- KettleCalls.deleteById [loaded]
-- flush
delete from kettle where id=?
-- KettleCalls.deleteById [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.deleteByName [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.name=?
-- flush
delete from kettle where id=?
-- KettleCalls.deleteByName [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.name=?
-- flush
-- KettleCalls.deleteThese [new, new empty]
-- flush
-- KettleCalls.deleteThese [same, same empty, changed, changed empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
delete from kettle where id=?
delete from kettle where id=?
-- KettleCalls.deleteThese [loaded, loaded changed]
-- flush
delete from kettle where id=?
delete from kettle where id=?
-- KettleCalls.deleteThese [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- KettleCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from kettle k1_0 where k1_0.id=? or k1_0.id=?
-- flush
-- KettleCalls.deleteTheseInBatch [loaded changed]
update kettle set created_at=?,name=?,updated_at=? where id=?
update kettle set created_at=?,name=?,updated_at=? where id=?
delete from kettle k1_0 where k1_0.id=? or k1_0.id=?
-- flush
-- KettleCalls.dropByName [there, there empty, gone]
delete from kettle k1_0 where k1_0.name=?
-- flush
-- KettleCalls.existsById [there, there empty, loaded, gone]
select count(*) from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.find [there, there empty, gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.find [loaded]
-- flush
-- KettleCalls.findAll [there, there empty, gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0
-- flush
-- KettleCalls.findAllById [there, there empty, loaded, gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id in (?,?)
-- flush
-- KettleCalls.findAllSorted [there, there empty, gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 order by k1_0.name
-- flush
-- KettleCalls.findAndDelete [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
delete from kettle where id=?
-- KettleCalls.findAndDelete [loaded]
-- flush
delete from kettle where id=?
-- KettleCalls.findAndDelete [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with NoSuchElementException
-- KettleCalls.findAndSave [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.findAndSave [loaded]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.findAndSave [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with NoSuchElementException
-- KettleCalls.findById [there, there empty, gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.findById [loaded]
-- flush
-- KettleCalls.findPage [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 offset ? rows fetch first ? rows only
select count(k1_0.id) from kettle k1_0
-- flush
-- KettleCalls.findPage [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 offset ? rows fetch first ? rows only
-- flush
-- KettleCalls.findTwice [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.findTwice [loaded]
-- flush
-- KettleCalls.findTwice [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.getReference [there, there empty, loaded, gone]
-- flush
-- KettleCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- KettleCalls.merge [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.merge [same, same empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.merge [changed, changed empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.merge [loaded]
-- flush
-- KettleCalls.merge [loaded changed]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.merge [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KettleCalls.persist [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- KettleCalls.persist [loaded]
-- flush
-- KettleCalls.persist [loaded changed]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.remove [new, new empty]
-- flush
-- KettleCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from kettle where id=?
-- KettleCalls.remove [gone]
-- flush
delete from kettle where id=?
-- fails with StaleObjectStateException
-- KettleCalls.removeByName [there, there empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.name=?
-- flush
delete from kettle where id=?
-- KettleCalls.removeByName [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.name=?
-- flush
-- KettleCalls.save [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.save [same, same empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.save [changed, changed empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.save [loaded]
-- flush
-- KettleCalls.save [loaded changed]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.save [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KettleCalls.saveAll [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.saveAll [same, same empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.saveAll [changed, changed empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.saveAll [loaded]
-- flush
-- KettleCalls.saveAll [loaded changed]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.saveAll [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KettleCalls.saveAndFlush [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.saveAndFlush [same, same empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.saveAndFlush [changed, changed empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
update kettle set created_at=?,name=?,updated_at=? where id=?
-- flush
-- KettleCalls.saveAndFlush [loaded]
-- flush
-- KettleCalls.saveAndFlush [loaded changed]
update kettle set created_at=?,name=?,updated_at=? where id=?
-- flush
-- KettleCalls.saveAndFlush [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- KettleCalls.saveTwice [new, new empty]
insert into kettle (created_at,name,updated_at) values (?,?,?)
-- flush
-- KettleCalls.saveTwice [same, same empty, unread]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
-- KettleCalls.saveTwice [changed, changed empty]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.saveTwice [loaded]
-- flush
-- KettleCalls.saveTwice [loaded changed]
-- flush
update kettle set created_at=?,name=?,updated_at=? where id=?
-- KettleCalls.saveTwice [gone]
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
select k1_0.id,k1_0.created_at,k1_0.name,k1_0.updated_at from kettle k1_0 where k1_0.id=?
-- fails with OptimisticLockException
-- DrinkCalls.count [there, there empty, gone]
select count(*) from drink d1_0
-- flush
-- DrinkCalls.delete [new, new empty]
-- flush
-- DrinkCalls.delete [same, changed, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
-- DrinkCalls.delete [same empty, changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
delete from drink where id=?
-- DrinkCalls.delete [loaded, loaded changed]
-- flush
delete from drink where id=?
-- DrinkCalls.delete [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.deleteAll [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteAll [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0
-- flush
-- DrinkCalls.deleteAllById [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteAllById [loaded]
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteAllById [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from drink d1_0 where d1_0.id in (?,?)
-- flush
-- DrinkCalls.deleteAllInBatch [there, there empty, gone]
delete from drink d1_0
-- flush
-- DrinkCalls.deleteById [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
delete from drink where id=?
-- DrinkCalls.deleteById [loaded]
-- flush
delete from drink where id=?
-- DrinkCalls.deleteById [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.deleteByName [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.name=?
-- flush
delete from drink where id=?
-- DrinkCalls.deleteByName [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.name=?
-- flush
-- DrinkCalls.deleteThese [new, new empty]
-- flush
-- DrinkCalls.deleteThese [same, changed, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteThese [same empty, changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteThese [loaded, loaded changed]
-- flush
delete from drink where id=?
delete from drink where id=?
-- DrinkCalls.deleteThese [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- DrinkCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from drink d1_0 where d1_0.id=? or d1_0.id=?
-- flush
-- DrinkCalls.deleteTheseInBatch [loaded changed]
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
delete from drink d1_0 where d1_0.id=? or d1_0.id=?
-- flush
-- DrinkCalls.dropByName [there, there empty, gone]
delete from drink d1_0 where d1_0.name=?
-- flush
-- DrinkCalls.existsById [there, there empty, loaded, gone]
select count(*) from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.find [there, there empty, gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.find [loaded]
-- flush
-- DrinkCalls.findAll [there, there empty, gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0
-- flush
-- DrinkCalls.findAllById [there, there empty, loaded, gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id in (?,?)
-- flush
-- DrinkCalls.findAllSorted [there, there empty, gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 order by d1_0.name
-- flush
-- DrinkCalls.findAndDelete [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
delete from drink where id=?
-- DrinkCalls.findAndDelete [loaded]
-- flush
delete from drink where id=?
-- DrinkCalls.findAndDelete [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- fails with NoSuchElementException
-- DrinkCalls.findAndSave [there]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.findAndSave [there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=? where id=?
-- DrinkCalls.findAndSave [loaded]
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.findAndSave [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- fails with NoSuchElementException
-- DrinkCalls.findById [there, there empty, gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.findById [loaded]
-- flush
-- DrinkCalls.findPage [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 offset ? rows fetch first ? rows only
select count(d1_0.id) from drink d1_0
-- flush
-- DrinkCalls.findPage [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 offset ? rows fetch first ? rows only
-- flush
-- DrinkCalls.findTwice [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.findTwice [loaded]
-- flush
-- DrinkCalls.findTwice [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.getReference [there, there empty, loaded, gone]
-- flush
-- DrinkCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- DrinkCalls.merge [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.merge [new empty]
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.merge [same, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.merge [same empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.merge [changed]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.merge [changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=? where id=?
-- DrinkCalls.merge [loaded]
-- flush
-- DrinkCalls.merge [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.merge [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- DrinkCalls.persist [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.persist [new empty]
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- DrinkCalls.persist [loaded]
-- flush
-- DrinkCalls.persist [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.remove [new, new empty]
-- flush
-- DrinkCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from drink where id=?
-- DrinkCalls.remove [gone]
-- flush
delete from drink where id=?
-- fails with StaleObjectStateException
-- DrinkCalls.removeByName [there, there empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.name=?
-- flush
delete from drink where id=?
-- DrinkCalls.removeByName [gone]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.name=?
-- flush
-- DrinkCalls.save [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.save [new empty]
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.save [same, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.save [same empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.save [changed]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.save [changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=? where id=?
-- DrinkCalls.save [loaded]
-- flush
-- DrinkCalls.save [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.save [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- DrinkCalls.saveAll [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.saveAll [new empty]
insert into drink (name,kind) values (?,'Drink')
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.saveAll [same, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.saveAll [same empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.saveAll [changed]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
-- DrinkCalls.saveAll [changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=? where id=?
update drink set name=? where id=?
-- DrinkCalls.saveAll [loaded]
-- flush
-- DrinkCalls.saveAll [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
-- DrinkCalls.saveAll [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- DrinkCalls.saveAndFlush [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.saveAndFlush [new empty]
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.saveAndFlush [same, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.saveAndFlush [same empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.saveAndFlush [changed]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
update drink set name=?,leaf=? where id=?
-- flush
-- DrinkCalls.saveAndFlush [changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
update drink set name=? where id=?
-- flush
-- DrinkCalls.saveAndFlush [loaded]
-- flush
-- DrinkCalls.saveAndFlush [loaded changed]
update drink set name=?,leaf=? where id=?
-- flush
-- DrinkCalls.saveAndFlush [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- DrinkCalls.saveTwice [new]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- DrinkCalls.saveTwice [new empty]
insert into drink (name,kind) values (?,'Drink')
-- flush
-- DrinkCalls.saveTwice [same, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- DrinkCalls.saveTwice [same empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
-- DrinkCalls.saveTwice [changed]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.saveTwice [changed empty]
select d1_0.id,d1_0.kind,d1_0.name,d1_0.leaf from drink d1_0 where d1_0.id=?
-- flush
update drink set name=? where id=?
-- DrinkCalls.saveTwice [loaded]
-- flush
-- DrinkCalls.saveTwice [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- DrinkCalls.saveTwice [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- TeaCalls.count [there, there empty, gone]
select count(*) from drink t1_0 where t1_0.kind='TEA'
-- flush
-- TeaCalls.delete [new, new empty]
-- flush
-- TeaCalls.delete [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
-- TeaCalls.delete [loaded, loaded changed]
-- flush
delete from drink where id=?
-- TeaCalls.delete [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.deleteAll [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA'
-- flush
delete from drink where id=?
delete from drink where id=?
-- TeaCalls.deleteAll [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA'
-- flush
-- TeaCalls.deleteAllById [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
delete from drink where id=?
-- TeaCalls.deleteAllById [loaded]
-- flush
delete from drink where id=?
delete from drink where id=?
-- TeaCalls.deleteAllById [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from drink t1_0 where t1_0.id in (?,?) and t1_0.kind='TEA'
-- flush
-- TeaCalls.deleteAllInBatch [there, there empty, gone]
delete from drink t1_0 where t1_0.kind='TEA'
-- flush
-- TeaCalls.deleteById [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
-- TeaCalls.deleteById [loaded]
-- flush
delete from drink where id=?
-- TeaCalls.deleteById [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.deleteByName [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.name=? and t1_0.kind='TEA'
-- flush
delete from drink where id=?
-- TeaCalls.deleteByName [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.name=? and t1_0.kind='TEA'
-- flush
-- TeaCalls.deleteThese [new, new empty]
-- flush
-- TeaCalls.deleteThese [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
delete from drink where id=?
-- TeaCalls.deleteThese [loaded, loaded changed]
-- flush
delete from drink where id=?
delete from drink where id=?
-- TeaCalls.deleteThese [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- TeaCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from drink t1_0 where (t1_0.id=? or t1_0.id=?) and t1_0.kind='TEA'
-- flush
-- TeaCalls.deleteTheseInBatch [loaded changed]
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
delete from drink t1_0 where (t1_0.id=? or t1_0.id=?) and t1_0.kind='TEA'
-- flush
-- TeaCalls.dropByName [there, there empty, gone]
delete from drink t1_0 where t1_0.name=? and t1_0.kind='TEA'
-- flush
-- TeaCalls.existsById [there, there empty, loaded, gone]
select count(*) from drink t1_0 where t1_0.id=? and t1_0.kind='TEA'
-- flush
-- TeaCalls.find [there, there empty, gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.find [loaded]
-- flush
-- TeaCalls.findAll [there, there empty, gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA'
-- flush
-- TeaCalls.findAllById [there, there empty, loaded, gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.id in (?,?) and t1_0.kind='TEA'
-- flush
-- TeaCalls.findAllSorted [there, there empty, gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' order by t1_0.name
-- flush
-- TeaCalls.findAndDelete [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
delete from drink where id=?
-- TeaCalls.findAndDelete [loaded]
-- flush
delete from drink where id=?
-- TeaCalls.findAndDelete [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with NoSuchElementException
-- TeaCalls.findAndSave [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.findAndSave [loaded]
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.findAndSave [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with NoSuchElementException
-- TeaCalls.findById [there, there empty, gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.findById [loaded]
-- flush
-- TeaCalls.findPage [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' offset ? rows fetch first ? rows only
select count(t1_0.id) from drink t1_0 where t1_0.kind='TEA'
-- flush
-- TeaCalls.findPage [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' offset ? rows fetch first ? rows only
-- flush
-- TeaCalls.findTwice [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.findTwice [loaded]
-- flush
-- TeaCalls.findTwice [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.getReference [there, there empty, loaded, gone]
-- flush
-- TeaCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- TeaCalls.merge [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.merge [same, same empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.merge [changed, changed empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.merge [loaded]
-- flush
-- TeaCalls.merge [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.merge [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- TeaCalls.persist [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- TeaCalls.persist [loaded]
-- flush
-- TeaCalls.persist [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.remove [new, new empty]
-- flush
-- TeaCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from drink where id=?
-- TeaCalls.remove [gone]
-- flush
delete from drink where id=?
-- fails with StaleObjectStateException
-- TeaCalls.removeByName [there, there empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.name=? and t1_0.kind='TEA'
-- flush
delete from drink where id=?
-- TeaCalls.removeByName [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.name=? and t1_0.kind='TEA'
-- flush
-- TeaCalls.save [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.save [same, same empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.save [changed, changed empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.save [loaded]
-- flush
-- TeaCalls.save [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.save [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- TeaCalls.saveAll [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.saveAll [same, same empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.saveAll [changed, changed empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
-- TeaCalls.saveAll [loaded]
-- flush
-- TeaCalls.saveAll [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
update drink set name=?,leaf=? where id=?
-- TeaCalls.saveAll [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- TeaCalls.saveAndFlush [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.saveAndFlush [same, same empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.saveAndFlush [changed, changed empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
update drink set name=?,leaf=? where id=?
-- flush
-- TeaCalls.saveAndFlush [loaded]
-- flush
-- TeaCalls.saveAndFlush [loaded changed]
update drink set name=?,leaf=? where id=?
-- flush
-- TeaCalls.saveAndFlush [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- TeaCalls.saveTwice [new, new empty]
insert into drink (name,leaf,kind) values (?,?,'TEA')
-- flush
-- TeaCalls.saveTwice [same, same empty, unread]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
-- TeaCalls.saveTwice [changed, changed empty]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.saveTwice [loaded]
-- flush
-- TeaCalls.saveTwice [loaded changed]
-- flush
update drink set name=?,leaf=? where id=?
-- TeaCalls.saveTwice [gone]
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
select t1_0.id,t1_0.name,t1_0.leaf from drink t1_0 where t1_0.kind='TEA' and t1_0.id=?
-- fails with OptimisticLockException
-- LampCalls.count [there, there empty, gone]
select count(*) from lamp l1_0
-- flush
-- LampCalls.delete [new, new empty]
-- flush
-- LampCalls.delete [same, changed, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.delete [same empty, changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from lamp where id=?
-- LampCalls.delete [loaded, loaded changed]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.delete [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.deleteAll [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteAll [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id
-- flush
delete from lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteAll [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id
-- flush
-- LampCalls.deleteAllById [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteAllById [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteAllById [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteAllById [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id in (?,?)),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- LampCalls.deleteAllInBatch [there, there empty, gone]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- LampCalls.deleteById [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteById [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from lamp where id=?
-- LampCalls.deleteById [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteById [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.deleteByName [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteByName [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
delete from lamp where id=?
-- LampCalls.deleteByName [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
-- LampCalls.deleteThese [new, new empty]
-- flush
-- LampCalls.deleteThese [same, changed, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteThese [same empty, changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteThese [loaded, loaded changed]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.deleteThese [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- LampCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=? or l1_0.id=?),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- LampCalls.deleteTheseInBatch [loaded changed]
update lamp set name=? where id=?
update lamp set name=? where id=?
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=? or l1_0.id=?),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- LampCalls.dropByName [there, there empty, gone]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- LampCalls.existsById [there, there empty, loaded, gone]
select count(*) from lamp l1_0 where l1_0.id=?
-- flush
-- LampCalls.find [there, there empty, gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.find [loaded]
-- flush
-- LampCalls.findAll [there, there empty, gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id
-- flush
-- LampCalls.findAllById [there, there empty, loaded, gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id in (?,?)
-- flush
-- LampCalls.findAllSorted [there, there empty, gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id order by l1_0.name
-- flush
-- LampCalls.findAndDelete [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.findAndDelete [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
delete from lamp where id=?
-- LampCalls.findAndDelete [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.findAndDelete [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- fails with NoSuchElementException
-- LampCalls.findAndSave [there, there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.findAndSave [loaded]
-- flush
update lamp set name=? where id=?
-- LampCalls.findAndSave [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- fails with NoSuchElementException
-- LampCalls.findById [there, there empty, gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.findById [loaded]
-- flush
-- LampCalls.findPage [there, there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id offset ? rows fetch first ? rows only
select count(l1_0.id) from lamp l1_0
-- flush
-- LampCalls.findPage [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id offset ? rows fetch first ? rows only
-- flush
-- LampCalls.findTwice [there, there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.findTwice [loaded]
-- flush
-- LampCalls.findTwice [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.getReference [there, there empty, loaded, gone]
-- flush
-- LampCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- LampCalls.merge [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.merge [new empty]
insert into lamp (name) values (?)
-- flush
-- LampCalls.merge [same, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.merge [same empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.merge [changed]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.merge [changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.merge [loaded]
-- flush
-- LampCalls.merge [loaded changed]
-- flush
update lamp set name=? where id=?
-- LampCalls.merge [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- LampCalls.persist [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.persist [new empty]
insert into lamp (name) values (?)
-- flush
-- LampCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- LampCalls.persist [loaded]
-- flush
-- LampCalls.persist [loaded changed]
-- flush
update lamp set name=? where id=?
-- LampCalls.remove [new, new empty]
-- flush
-- LampCalls.remove [same, changed, loaded, loaded changed, unread]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.remove [same empty, changed empty]
-- flush
delete from lamp where id=?
-- LampCalls.remove [gone]
-- flush
delete from desk_lamp where id=?
-- fails with StaleObjectStateException
-- LampCalls.removeByName [there]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- LampCalls.removeByName [there empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
delete from lamp where id=?
-- LampCalls.removeByName [gone]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name=?
-- flush
-- LampCalls.save [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.save [new empty]
insert into lamp (name) values (?)
-- flush
-- LampCalls.save [same, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.save [same empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.save [changed]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.save [changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.save [loaded]
-- flush
-- LampCalls.save [loaded changed]
-- flush
update lamp set name=? where id=?
-- LampCalls.save [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- LampCalls.saveAll [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.saveAll [new empty]
insert into lamp (name) values (?)
insert into lamp (name) values (?)
-- flush
-- LampCalls.saveAll [same, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.saveAll [same empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.saveAll [changed]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
update lamp set name=? where id=?
-- LampCalls.saveAll [changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
update lamp set name=? where id=?
update lamp set name=? where id=?
-- LampCalls.saveAll [loaded]
-- flush
-- LampCalls.saveAll [loaded changed]
-- flush
update lamp set name=? where id=?
update lamp set name=? where id=?
-- LampCalls.saveAll [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- LampCalls.saveAndFlush [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.saveAndFlush [new empty]
insert into lamp (name) values (?)
-- flush
-- LampCalls.saveAndFlush [same, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.saveAndFlush [same empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.saveAndFlush [changed]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
update lamp set name=? where id=?
-- flush
-- LampCalls.saveAndFlush [changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
update lamp set name=? where id=?
-- flush
-- LampCalls.saveAndFlush [loaded]
-- flush
-- LampCalls.saveAndFlush [loaded changed]
update lamp set name=? where id=?
-- flush
-- LampCalls.saveAndFlush [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- LampCalls.saveTwice [new]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- LampCalls.saveTwice [new empty]
insert into lamp (name) values (?)
-- flush
-- LampCalls.saveTwice [same, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- LampCalls.saveTwice [same empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
-- LampCalls.saveTwice [changed]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.saveTwice [changed empty]
select l1_0.id,case when l1_1.id is not null then 1 when l1_0.id is not null then 0 end,l1_0.name,l1_1.height from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.id=?
-- flush
update lamp set name=? where id=?
-- LampCalls.saveTwice [loaded]
-- flush
-- LampCalls.saveTwice [loaded changed]
-- flush
update lamp set name=? where id=?
-- LampCalls.saveTwice [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- DeskLampCalls.count [there, there empty, gone]
select count(*) from desk_lamp dl1_0
-- flush
-- DeskLampCalls.delete [new, new empty]
-- flush
-- DeskLampCalls.delete [same, same empty, changed, changed empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.delete [loaded, loaded changed]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.delete [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.deleteAll [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteAll [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id
-- flush
-- DeskLampCalls.deleteAllById [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteAllById [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteAllById [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id in (?,?)),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- DeskLampCalls.deleteAllInBatch [there, there empty, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- DeskLampCalls.deleteById [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteById [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteById [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.deleteByName [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_1.name=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteByName [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_1.name=?
-- flush
-- DeskLampCalls.deleteThese [new, new empty]
-- flush
-- DeskLampCalls.deleteThese [same, same empty, changed, changed empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteThese [loaded, loaded changed]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.deleteThese [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- DeskLampCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=? or dl1_0.id=?),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- DeskLampCalls.deleteTheseInBatch [loaded changed]
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=? or dl1_0.id=?),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- DeskLampCalls.dropByName [there, there empty, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_1.name=?),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- DeskLampCalls.existsById [there, there empty, loaded, gone]
select count(*) from desk_lamp dl1_0 where dl1_0.id=?
-- flush
-- DeskLampCalls.find [there, there empty, gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.find [loaded]
-- flush
-- DeskLampCalls.findAll [there, there empty, gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id
-- flush
-- DeskLampCalls.findAllById [there, there empty, loaded, gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id in (?,?)
-- flush
-- DeskLampCalls.findAllSorted [there, there empty, gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id order by dl1_1.name
-- flush
-- DeskLampCalls.findAndDelete [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.findAndDelete [loaded]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.findAndDelete [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with NoSuchElementException
-- DeskLampCalls.findAndSave [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
-- DeskLampCalls.findAndSave [loaded]
-- flush
update lamp set name=? where id=?
-- DeskLampCalls.findAndSave [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with NoSuchElementException
-- DeskLampCalls.findById [there, there empty, gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.findById [loaded]
-- flush
-- DeskLampCalls.findPage [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id offset ? rows fetch first ? rows only
select count(dl1_0.id) from desk_lamp dl1_0
-- flush
-- DeskLampCalls.findPage [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id offset ? rows fetch first ? rows only
-- flush
-- DeskLampCalls.findTwice [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.findTwice [loaded]
-- flush
-- DeskLampCalls.findTwice [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.getReference [there, there empty, loaded, gone]
-- flush
-- DeskLampCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- DeskLampCalls.merge [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.merge [same, same empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.merge [changed, changed empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.merge [loaded]
-- flush
-- DeskLampCalls.merge [loaded changed]
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.merge [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- DeskLampCalls.persist [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- DeskLampCalls.persist [loaded]
-- flush
-- DeskLampCalls.persist [loaded changed]
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.remove [new, new empty]
-- flush
-- DeskLampCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.remove [gone]
-- flush
delete from desk_lamp where id=?
-- fails with StaleObjectStateException
-- DeskLampCalls.removeByName [there, there empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_1.name=?
-- flush
delete from desk_lamp where id=?
delete from lamp where id=?
-- DeskLampCalls.removeByName [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_1.name=?
-- flush
-- DeskLampCalls.save [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.save [same, same empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.save [changed, changed empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.save [loaded]
-- flush
-- DeskLampCalls.save [loaded changed]
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.save [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- DeskLampCalls.saveAll [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.saveAll [same, same empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.saveAll [changed, changed empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.saveAll [loaded]
-- flush
-- DeskLampCalls.saveAll [loaded changed]
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.saveAll [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- DeskLampCalls.saveAndFlush [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.saveAndFlush [same, same empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.saveAndFlush [changed, changed empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- flush
-- DeskLampCalls.saveAndFlush [loaded]
-- flush
-- DeskLampCalls.saveAndFlush [loaded changed]
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- flush
-- DeskLampCalls.saveAndFlush [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- DeskLampCalls.saveTwice [new, new empty]
insert into lamp (name) values (?)
insert into desk_lamp (height,id) values (?,?)
-- flush
-- DeskLampCalls.saveTwice [same, same empty, unread]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
-- DeskLampCalls.saveTwice [changed, changed empty]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.saveTwice [loaded]
-- flush
-- DeskLampCalls.saveTwice [loaded changed]
-- flush
update lamp set name=? where id=?
update desk_lamp set height=? where id=?
-- DeskLampCalls.saveTwice [gone]
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
select dl1_0.id,dl1_1.name,dl1_0.height from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.id=?
-- fails with OptimisticLockException
-- CrateCalls.count [there, there empty, gone]
select count(*) from crate c1_0
-- flush
-- CrateCalls.delete [new, new empty]
-- flush
-- CrateCalls.delete [same, same empty, changed, changed empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
delete from crate where id=?
-- CrateCalls.delete [loaded, loaded changed]
-- flush
delete from crate where id=?
-- CrateCalls.delete [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.deleteAll [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0
-- flush
delete from crate where id=?
delete from crate where id=?
-- CrateCalls.deleteAll [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0
-- flush
-- CrateCalls.deleteAllById [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
delete from crate where id=?
delete from crate where id=?
-- CrateCalls.deleteAllById [loaded]
-- flush
delete from crate where id=?
delete from crate where id=?
-- CrateCalls.deleteAllById [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from crate c1_0 where c1_0.id in (?,?)
-- flush
-- CrateCalls.deleteAllInBatch [there, there empty, gone]
delete from crate c1_0
-- flush
-- CrateCalls.deleteById [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
delete from crate where id=?
-- CrateCalls.deleteById [loaded]
-- flush
delete from crate where id=?
-- CrateCalls.deleteById [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.deleteByName [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.name=?
-- flush
delete from crate where id=?
-- CrateCalls.deleteByName [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.name=?
-- flush
-- CrateCalls.deleteThese [new, new empty]
-- flush
-- CrateCalls.deleteThese [same, same empty, changed, changed empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
delete from crate where id=?
delete from crate where id=?
-- CrateCalls.deleteThese [loaded, loaded changed]
-- flush
delete from crate where id=?
delete from crate where id=?
-- CrateCalls.deleteThese [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- CrateCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from crate c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CrateCalls.deleteTheseInBatch [loaded changed]
update crate set name=?,height=?,width=? where id=?
update crate set name=?,height=?,width=? where id=?
delete from crate c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CrateCalls.dropByName [there, there empty, gone]
delete from crate c1_0 where c1_0.name=?
-- flush
-- CrateCalls.existsById [there, there empty, loaded, gone]
select count(*) from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.find [there, there empty, gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.find [loaded]
-- flush
-- CrateCalls.findAll [there, there empty, gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0
-- flush
-- CrateCalls.findAllById [there, there empty, loaded, gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id in (?,?)
-- flush
-- CrateCalls.findAllSorted [there, there empty, gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 order by c1_0.name
-- flush
-- CrateCalls.findAndDelete [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
delete from crate where id=?
-- CrateCalls.findAndDelete [loaded]
-- flush
delete from crate where id=?
-- CrateCalls.findAndDelete [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CrateCalls.findAndSave [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.findAndSave [loaded]
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.findAndSave [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CrateCalls.findById [there, there empty, gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.findById [loaded]
-- flush
-- CrateCalls.findPage [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 offset ? rows fetch first ? rows only
select count(c1_0.id) from crate c1_0
-- flush
-- CrateCalls.findPage [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 offset ? rows fetch first ? rows only
-- flush
-- CrateCalls.findTwice [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.findTwice [loaded]
-- flush
-- CrateCalls.findTwice [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.getReference [there, there empty, loaded, gone]
-- flush
-- CrateCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- CrateCalls.merge [new, new empty]
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.merge [same, same empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.merge [changed, changed empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.merge [loaded]
-- flush
-- CrateCalls.merge [loaded changed]
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.merge [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CrateCalls.persist [new, new empty]
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- CrateCalls.persist [loaded]
-- flush
-- CrateCalls.persist [loaded changed]
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.remove [new, new empty]
-- flush
-- CrateCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from crate where id=?
-- CrateCalls.remove [gone]
-- flush
delete from crate where id=?
-- fails with StaleObjectStateException
-- CrateCalls.removeByName [there, there empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.name=?
-- flush
delete from crate where id=?
-- CrateCalls.removeByName [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.name=?
-- flush
-- CrateCalls.save [new, new empty]
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.save [same, same empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.save [changed, changed empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.save [loaded]
-- flush
-- CrateCalls.save [loaded changed]
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.save [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CrateCalls.saveAll [new, new empty]
insert into crate (name,height,width) values (?,?,?)
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.saveAll [same, same empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.saveAll [changed, changed empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
update crate set name=?,height=?,width=? where id=?
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.saveAll [loaded]
-- flush
-- CrateCalls.saveAll [loaded changed]
-- flush
update crate set name=?,height=?,width=? where id=?
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.saveAll [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CrateCalls.saveAndFlush [new, new empty]
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.saveAndFlush [same, same empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.saveAndFlush [changed, changed empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
update crate set name=?,height=?,width=? where id=?
-- flush
-- CrateCalls.saveAndFlush [loaded]
-- flush
-- CrateCalls.saveAndFlush [loaded changed]
update crate set name=?,height=?,width=? where id=?
-- flush
-- CrateCalls.saveAndFlush [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CrateCalls.saveTwice [new, new empty]
insert into crate (name,height,width) values (?,?,?)
-- flush
-- CrateCalls.saveTwice [same, same empty, unread]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
-- CrateCalls.saveTwice [changed, changed empty]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.saveTwice [loaded]
-- flush
-- CrateCalls.saveTwice [loaded changed]
-- flush
update crate set name=?,height=?,width=? where id=?
-- CrateCalls.saveTwice [gone]
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
select c1_0.id,c1_0.name,c1_0.height,c1_0.width from crate c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- NoteCalls.count [there, there empty, gone]
select count(*) from note n1_0
-- flush
-- NoteCalls.delete [new, new empty]
-- flush
-- NoteCalls.delete [same, same empty, changed, changed empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
delete from note where id=?
-- NoteCalls.delete [loaded, loaded changed]
-- flush
delete from note where id=?
-- NoteCalls.delete [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.deleteAll [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0
-- flush
delete from note where id=?
delete from note where id=?
-- NoteCalls.deleteAll [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0
-- flush
-- NoteCalls.deleteAllById [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
delete from note where id=?
delete from note where id=?
-- NoteCalls.deleteAllById [loaded]
-- flush
delete from note where id=?
delete from note where id=?
-- NoteCalls.deleteAllById [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from note n1_0 where n1_0.id in (?,?)
-- flush
-- NoteCalls.deleteAllInBatch [there, there empty, gone]
delete from note n1_0
-- flush
-- NoteCalls.deleteById [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
delete from note where id=?
-- NoteCalls.deleteById [loaded]
-- flush
delete from note where id=?
-- NoteCalls.deleteById [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.deleteByName [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.name=?
-- flush
delete from note where id=?
-- NoteCalls.deleteByName [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.name=?
-- flush
-- NoteCalls.deleteThese [new, new empty]
-- flush
-- NoteCalls.deleteThese [same, same empty, changed, changed empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
delete from note where id=?
delete from note where id=?
-- NoteCalls.deleteThese [loaded, loaded changed]
-- flush
delete from note where id=?
delete from note where id=?
-- NoteCalls.deleteThese [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- NoteCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from note n1_0 where n1_0.id=? or n1_0.id=?
-- flush
-- NoteCalls.deleteTheseInBatch [loaded changed]
update note set editor=?,maker_id=?,name=? where id=?
update note set editor=?,maker_id=?,name=? where id=?
delete from note n1_0 where n1_0.id=? or n1_0.id=?
-- flush
-- NoteCalls.dropByName [there, there empty, gone]
delete from note n1_0 where n1_0.name=?
-- flush
-- NoteCalls.existsById [there, there empty, loaded, gone]
select count(*) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.find [there, there empty, gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.find [loaded]
-- flush
-- NoteCalls.findAll [there, there empty, gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0
-- flush
-- NoteCalls.findAllById [there, there empty, loaded, gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id in (?,?)
-- flush
-- NoteCalls.findAllSorted [there, there empty, gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 order by n1_0.name
-- flush
-- NoteCalls.findAndDelete [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
delete from note where id=?
-- NoteCalls.findAndDelete [loaded]
-- flush
delete from note where id=?
-- NoteCalls.findAndDelete [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with NoSuchElementException
-- NoteCalls.findAndSave [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.findAndSave [loaded]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.findAndSave [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with NoSuchElementException
-- NoteCalls.findById [there, there empty, gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.findById [loaded]
-- flush
-- NoteCalls.findPage [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 offset ? rows fetch first ? rows only
select count(n1_0.id) from note n1_0
-- flush
-- NoteCalls.findPage [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 offset ? rows fetch first ? rows only
-- flush
-- NoteCalls.findTwice [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.findTwice [loaded]
-- flush
-- NoteCalls.findTwice [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.getReference [there, there empty, loaded, gone]
-- flush
-- NoteCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- NoteCalls.merge [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.merge [same, same empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.merge [changed, changed empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.merge [loaded]
-- flush
-- NoteCalls.merge [loaded changed]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.merge [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with OptimisticLockException
-- NoteCalls.persist [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- NoteCalls.persist [loaded]
-- flush
-- NoteCalls.persist [loaded changed]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.remove [new, new empty]
-- flush
-- NoteCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from note where id=?
-- NoteCalls.remove [gone]
-- flush
delete from note where id=?
-- fails with StaleObjectStateException
-- NoteCalls.removeByName [there, there empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.name=?
-- flush
delete from note where id=?
-- NoteCalls.removeByName [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.name=?
-- flush
-- NoteCalls.save [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.save [same, same empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.save [changed, changed empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.save [loaded]
-- flush
-- NoteCalls.save [loaded changed]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.save [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with OptimisticLockException
-- NoteCalls.saveAll [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.saveAll [same, same empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.saveAll [changed, changed empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
update note set editor=?,maker_id=?,name=? where id=?
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.saveAll [loaded]
-- flush
-- NoteCalls.saveAll [loaded changed]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.saveAll [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with OptimisticLockException
-- NoteCalls.saveAndFlush [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.saveAndFlush [same, same empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.saveAndFlush [changed, changed empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
update note set editor=?,maker_id=?,name=? where id=?
-- flush
-- NoteCalls.saveAndFlush [loaded]
-- flush
-- NoteCalls.saveAndFlush [loaded changed]
update note set editor=?,maker_id=?,name=? where id=?
-- flush
-- NoteCalls.saveAndFlush [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with OptimisticLockException
-- NoteCalls.saveTwice [new, new empty]
insert into note (author,maker_id,name) values (?,?,?)
-- flush
-- NoteCalls.saveTwice [same, same empty, unread]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
-- NoteCalls.saveTwice [changed, changed empty]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.saveTwice [loaded]
-- flush
-- NoteCalls.saveTwice [loaded changed]
-- flush
update note set editor=?,maker_id=?,name=? where id=?
-- NoteCalls.saveTwice [gone]
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
select n1_0.id,n1_0.author,n1_0.editor,n1_0.maker_id,n1_0.name,upper(n1_0.name) from note n1_0 where n1_0.id=?
-- fails with OptimisticLockException
-- ToyCalls.count [there, there empty, gone]
select count(*) from toy t1_0 where (t1_0.is_gone = false)
-- flush
-- ToyCalls.delete [new, new empty]
-- flush
-- ToyCalls.delete [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.delete [loaded, loaded changed]
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.delete [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteAll [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
update toy set is_gone = true where id = ?
-- ToyCalls.deleteAll [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteAllById [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
update toy set is_gone = true where id = ?
-- ToyCalls.deleteAllById [loaded]
-- flush
update toy set is_gone = true where id = ?
update toy set is_gone = true where id = ?
-- ToyCalls.deleteAllById [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from toy t1_0 where t1_0.id in (?,?) and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteAllInBatch [there, there empty, gone]
delete from toy t1_0 where (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteById [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.deleteById [loaded]
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.deleteById [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteByName [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) and t1_0.name=?
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.deleteByName [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) and t1_0.name=?
-- flush
-- ToyCalls.deleteThese [new, new empty]
-- flush
-- ToyCalls.deleteThese [same, same empty, changed, changed empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
update toy set is_gone = true where id = ?
-- ToyCalls.deleteThese [loaded, loaded changed]
-- flush
update toy set is_gone = true where id = ?
update toy set is_gone = true where id = ?
-- ToyCalls.deleteThese [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ToyCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from toy t1_0 where (t1_0.id=? or t1_0.id=?) and (t1_0.is_gone = false)
-- flush
-- ToyCalls.deleteTheseInBatch [loaded changed]
update toy set is_gone=?,name=? where id=?
update toy set is_gone=?,name=? where id=?
delete from toy t1_0 where (t1_0.id=? or t1_0.id=?) and (t1_0.is_gone = false)
-- flush
-- ToyCalls.dropByName [there, there empty, gone]
delete from toy t1_0 where t1_0.name=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.existsById [there, there empty, loaded, gone]
select count(*) from toy t1_0 where (t1_0.is_gone = false) and t1_0.id=?
-- flush
-- ToyCalls.find [there, there empty, gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.find [loaded]
-- flush
-- ToyCalls.findAll [there, there empty, gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false)
-- flush
-- ToyCalls.findAllById [there, there empty, loaded, gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) and t1_0.id in (?,?)
-- flush
-- ToyCalls.findAllSorted [there, there empty, gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) order by t1_0.name
-- flush
-- ToyCalls.findAndDelete [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.findAndDelete [loaded]
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.findAndDelete [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with NoSuchElementException
-- ToyCalls.findAndSave [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.findAndSave [loaded]
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.findAndSave [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with NoSuchElementException
-- ToyCalls.findById [there, there empty, gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.findById [loaded]
-- flush
-- ToyCalls.findPage [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) offset ? rows fetch first ? rows only
select count(t1_0.id) from toy t1_0 where (t1_0.is_gone = false)
-- flush
-- ToyCalls.findPage [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) offset ? rows fetch first ? rows only
-- flush
-- ToyCalls.findTwice [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.findTwice [loaded]
-- flush
-- ToyCalls.findTwice [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ToyCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ToyCalls.merge [new, new empty]
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.merge [same, same empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.merge [changed, changed empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.merge [loaded]
-- flush
-- ToyCalls.merge [loaded changed]
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.merge [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with OptimisticLockException
-- ToyCalls.persist [new, new empty]
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- ToyCalls.persist [loaded]
-- flush
-- ToyCalls.persist [loaded changed]
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.remove [new, new empty]
-- flush
-- ToyCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, gone, unread]
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.removeByName [there, there empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) and t1_0.name=?
-- flush
update toy set is_gone = true where id = ?
-- ToyCalls.removeByName [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where (t1_0.is_gone = false) and t1_0.name=?
-- flush
-- ToyCalls.save [new, new empty]
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.save [same, same empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.save [changed, changed empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.save [loaded]
-- flush
-- ToyCalls.save [loaded changed]
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.save [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with OptimisticLockException
-- ToyCalls.saveAll [new, new empty]
insert into toy (is_gone,name) values (?,?)
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.saveAll [same, same empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.saveAll [changed, changed empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone=?,name=? where id=?
update toy set is_gone=?,name=? where id=?
-- ToyCalls.saveAll [loaded]
-- flush
-- ToyCalls.saveAll [loaded changed]
-- flush
update toy set is_gone=?,name=? where id=?
update toy set is_gone=?,name=? where id=?
-- ToyCalls.saveAll [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with OptimisticLockException
-- ToyCalls.saveAndFlush [new, new empty]
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.saveAndFlush [same, same empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.saveAndFlush [changed, changed empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
update toy set is_gone=?,name=? where id=?
-- flush
-- ToyCalls.saveAndFlush [loaded]
-- flush
-- ToyCalls.saveAndFlush [loaded changed]
update toy set is_gone=?,name=? where id=?
-- flush
-- ToyCalls.saveAndFlush [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with OptimisticLockException
-- ToyCalls.saveTwice [new, new empty]
insert into toy (is_gone,name) values (?,?)
-- flush
-- ToyCalls.saveTwice [same, same empty, unread]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
-- ToyCalls.saveTwice [changed, changed empty]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.saveTwice [loaded]
-- flush
-- ToyCalls.saveTwice [loaded changed]
-- flush
update toy set is_gone=?,name=? where id=?
-- ToyCalls.saveTwice [gone]
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
select t1_0.id,t1_0.is_gone,t1_0.name from toy t1_0 where t1_0.id=? and (t1_0.is_gone = false)
-- fails with OptimisticLockException
-- DollCalls.count [there, there empty, gone]
select count(*) from doll d1_0
-- flush
-- DollCalls.delete [new, new empty]
-- flush
-- DollCalls.delete [same, same empty, changed, changed empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
delete from doll where id=?
-- DollCalls.delete [loaded, loaded changed]
-- flush
delete from doll where id=?
-- DollCalls.delete [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.deleteAll [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0
-- flush
delete from doll where id=?
delete from doll where id=?
-- DollCalls.deleteAll [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0
-- flush
-- DollCalls.deleteAllById [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
delete from doll where id=?
delete from doll where id=?
-- DollCalls.deleteAllById [loaded]
-- flush
delete from doll where id=?
delete from doll where id=?
-- DollCalls.deleteAllById [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from doll d1_0 where d1_0.id in (?,?)
-- flush
-- DollCalls.deleteAllInBatch [there, there empty, gone]
delete from doll d1_0
-- flush
-- DollCalls.deleteById [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
delete from doll where id=?
-- DollCalls.deleteById [loaded]
-- flush
delete from doll where id=?
-- DollCalls.deleteById [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.deleteByName [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.name=?
-- flush
delete from doll where id=?
-- DollCalls.deleteByName [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.name=?
-- flush
-- DollCalls.deleteThese [new, new empty]
-- flush
-- DollCalls.deleteThese [same, same empty, changed, changed empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
delete from doll where id=?
delete from doll where id=?
-- DollCalls.deleteThese [loaded, loaded changed]
-- flush
delete from doll where id=?
delete from doll where id=?
-- DollCalls.deleteThese [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- DollCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from doll d1_0 where d1_0.id=? or d1_0.id=?
-- flush
-- DollCalls.deleteTheseInBatch [loaded changed]
update doll set is_gone=?,name=? where id=?
update doll set is_gone=?,name=? where id=?
delete from doll d1_0 where d1_0.id=? or d1_0.id=?
-- flush
-- DollCalls.dropByName [there, there empty, gone]
delete from doll d1_0 where d1_0.name=?
-- flush
-- DollCalls.existsById [there, there empty, loaded, gone]
select count(*) from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.find [there, there empty, gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.find [loaded]
-- flush
-- DollCalls.findAll [there, there empty, gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0
-- flush
-- DollCalls.findAllById [there, there empty, loaded, gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id in (?,?)
-- flush
-- DollCalls.findAllSorted [there, there empty, gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 order by d1_0.name
-- flush
-- DollCalls.findAndDelete [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
delete from doll where id=?
-- DollCalls.findAndDelete [loaded]
-- flush
delete from doll where id=?
-- DollCalls.findAndDelete [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with NoSuchElementException
-- DollCalls.findAndSave [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.findAndSave [loaded]
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.findAndSave [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with NoSuchElementException
-- DollCalls.findById [there, there empty, gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.findById [loaded]
-- flush
-- DollCalls.findPage [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 offset ? rows fetch first ? rows only
select count(d1_0.id) from doll d1_0
-- flush
-- DollCalls.findPage [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 offset ? rows fetch first ? rows only
-- flush
-- DollCalls.findTwice [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.findTwice [loaded]
-- flush
-- DollCalls.findTwice [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.getReference [there, there empty, loaded, gone]
-- flush
-- DollCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- DollCalls.merge [new, new empty]
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.merge [same, same empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.merge [changed, changed empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.merge [loaded]
-- flush
-- DollCalls.merge [loaded changed]
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.merge [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with OptimisticLockException
-- DollCalls.persist [new, new empty]
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- DollCalls.persist [loaded]
-- flush
-- DollCalls.persist [loaded changed]
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.remove [new, new empty]
-- flush
-- DollCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from doll where id=?
-- DollCalls.remove [gone]
-- flush
delete from doll where id=?
-- fails with StaleObjectStateException
-- DollCalls.removeByName [there, there empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.name=?
-- flush
delete from doll where id=?
-- DollCalls.removeByName [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.name=?
-- flush
-- DollCalls.save [new, new empty]
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.save [same, same empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.save [changed, changed empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.save [loaded]
-- flush
-- DollCalls.save [loaded changed]
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.save [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with OptimisticLockException
-- DollCalls.saveAll [new, new empty]
insert into doll (is_gone,name) values (?,?)
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.saveAll [same, same empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.saveAll [changed, changed empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
update doll set is_gone=?,name=? where id=?
update doll set is_gone=?,name=? where id=?
-- DollCalls.saveAll [loaded]
-- flush
-- DollCalls.saveAll [loaded changed]
-- flush
update doll set is_gone=?,name=? where id=?
update doll set is_gone=?,name=? where id=?
-- DollCalls.saveAll [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with OptimisticLockException
-- DollCalls.saveAndFlush [new, new empty]
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.saveAndFlush [same, same empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.saveAndFlush [changed, changed empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
update doll set is_gone=?,name=? where id=?
-- flush
-- DollCalls.saveAndFlush [loaded]
-- flush
-- DollCalls.saveAndFlush [loaded changed]
update doll set is_gone=?,name=? where id=?
-- flush
-- DollCalls.saveAndFlush [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with OptimisticLockException
-- DollCalls.saveTwice [new, new empty]
insert into doll (is_gone,name) values (?,?)
-- flush
-- DollCalls.saveTwice [same, same empty, unread]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
-- DollCalls.saveTwice [changed, changed empty]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.saveTwice [loaded]
-- flush
-- DollCalls.saveTwice [loaded changed]
-- flush
update doll set is_gone=?,name=? where id=?
-- DollCalls.saveTwice [gone]
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
select d1_0.id,d1_0.is_gone,d1_0.name from doll d1_0 where d1_0.id=?
-- fails with OptimisticLockException
-- PriceCalls.count [there, there empty, gone]
select count(*) from price p1_0
-- flush
-- PriceCalls.delete [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
delete from price where code=? and shop=?
-- PriceCalls.delete [loaded, loaded changed]
-- flush
delete from price where code=? and shop=?
-- PriceCalls.deleteAll [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0
-- flush
delete from price where code=? and shop=?
delete from price where code=? and shop=?
-- PriceCalls.deleteAll [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0
-- flush
-- PriceCalls.deleteAllById [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
delete from price where code=? and shop=?
delete from price where code=? and shop=?
-- PriceCalls.deleteAllById [loaded]
-- flush
delete from price where code=? and shop=?
delete from price where code=? and shop=?
-- PriceCalls.deleteAllById [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from price p1_0 where (p1_0.code,p1_0.shop)=(?,?) or (p1_0.code,p1_0.shop)=(?,?)
-- flush
-- PriceCalls.deleteAllInBatch [there, there empty, gone]
delete from price p1_0
-- flush
-- PriceCalls.deleteById [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
delete from price where code=? and shop=?
-- PriceCalls.deleteById [loaded]
-- flush
delete from price where code=? and shop=?
-- PriceCalls.deleteById [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.deleteByName [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where p1_0.name=?
-- flush
delete from price where code=? and shop=?
-- PriceCalls.deleteByName [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where p1_0.name=?
-- flush
-- PriceCalls.deleteThese [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
delete from price where code=? and shop=?
delete from price where code=? and shop=?
-- PriceCalls.deleteThese [loaded, loaded changed]
-- flush
delete from price where code=? and shop=?
delete from price where code=? and shop=?
-- PriceCalls.deleteTheseInBatch [new, new empty, same, same empty, changed, changed empty, loaded, gone, unread]
delete from price p1_0 where (p1_0.code,p1_0.shop)=(?,?) or (p1_0.code,p1_0.shop)=(?,?)
-- flush
-- PriceCalls.deleteTheseInBatch [loaded changed]
update price set name=? where code=? and shop=?
update price set name=? where code=? and shop=?
delete from price p1_0 where (p1_0.code,p1_0.shop)=(?,?) or (p1_0.code,p1_0.shop)=(?,?)
-- flush
-- PriceCalls.dropByName [there, there empty, gone]
delete from price p1_0 where p1_0.name=?
-- flush
-- PriceCalls.existsById [there, there empty, loaded, gone]
select count(*) from price p1_0 where p1_0.code=? and p1_0.shop=?
-- flush
-- PriceCalls.find [there, there empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.find [loaded]
-- flush
-- PriceCalls.findAll [there, there empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0
-- flush
-- PriceCalls.findAllById [there, there empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.findAllById [loaded]
-- flush
-- PriceCalls.findAllSorted [there, there empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 order by p1_0.name
-- flush
-- PriceCalls.findAndDelete [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
delete from price where code=? and shop=?
-- PriceCalls.findAndDelete [loaded]
-- flush
delete from price where code=? and shop=?
-- PriceCalls.findAndDelete [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- fails with NoSuchElementException
-- PriceCalls.findAndSave [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.findAndSave [loaded]
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.findAndSave [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- fails with NoSuchElementException
-- PriceCalls.findById [there, there empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.findById [loaded]
-- flush
-- PriceCalls.findPage [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 offset ? rows fetch first ? rows only
select count(*) from price p1_0
-- flush
-- PriceCalls.findPage [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 offset ? rows fetch first ? rows only
-- flush
-- PriceCalls.findTwice [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.findTwice [loaded]
-- flush
-- PriceCalls.findTwice [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PriceCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PriceCalls.merge [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
insert into price (name,code,shop) values (?,?,?)
-- PriceCalls.merge [same, same empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.merge [changed, changed empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.merge [loaded]
-- flush
-- PriceCalls.merge [loaded changed]
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.persist [new, new empty, gone]
-- flush
insert into price (name,code,shop) values (?,?,?)
-- PriceCalls.persist [same, same empty, changed, changed empty, unread]
-- flush
insert into price (name,code,shop) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- PriceCalls.persist [loaded]
-- flush
-- PriceCalls.persist [loaded changed]
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.remove [new, new empty, gone]
select null,p1_0.name from price p1_0 where p1_0.code=? and p1_0.shop=?
-- flush
-- PriceCalls.remove [same, same empty, changed, changed empty, unread]
select null,p1_0.name from price p1_0 where p1_0.code=? and p1_0.shop=?
-- flush
delete from price where code=? and shop=?
-- PriceCalls.remove [loaded, loaded changed]
-- flush
delete from price where code=? and shop=?
-- PriceCalls.removeByName [there, there empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where p1_0.name=?
-- flush
delete from price where code=? and shop=?
-- PriceCalls.removeByName [gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where p1_0.name=?
-- flush
-- PriceCalls.save [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
insert into price (name,code,shop) values (?,?,?)
-- PriceCalls.save [same, same empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.save [changed, changed empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.save [loaded]
-- flush
-- PriceCalls.save [loaded changed]
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.saveAll [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
insert into price (name,code,shop) values (?,?,?)
insert into price (name,code,shop) values (?,?,?)
-- PriceCalls.saveAll [same, same empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.saveAll [changed, changed empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
update price set name=? where code=? and shop=?
update price set name=? where code=? and shop=?
-- PriceCalls.saveAll [loaded]
-- flush
-- PriceCalls.saveAll [loaded changed]
-- flush
update price set name=? where code=? and shop=?
update price set name=? where code=? and shop=?
-- PriceCalls.saveAndFlush [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
insert into price (name,code,shop) values (?,?,?)
-- flush
-- PriceCalls.saveAndFlush [same, same empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.saveAndFlush [changed, changed empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
update price set name=? where code=? and shop=?
-- flush
-- PriceCalls.saveAndFlush [loaded]
-- flush
-- PriceCalls.saveAndFlush [loaded changed]
update price set name=? where code=? and shop=?
-- flush
-- PriceCalls.saveTwice [new, new empty, gone]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
insert into price (name,code,shop) values (?,?,?)
-- PriceCalls.saveTwice [same, same empty, unread]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
-- PriceCalls.saveTwice [changed, changed empty]
select p1_0.code,p1_0.shop,p1_0.name from price p1_0 where (p1_0.code,p1_0.shop) in ((?,?))
-- flush
update price set name=? where code=? and shop=?
-- PriceCalls.saveTwice [loaded]
-- flush
-- PriceCalls.saveTwice [loaded changed]
-- flush
update price set name=? where code=? and shop=?
-- SeatCalls.count [there, there empty, gone]
select count(*) from seat s1_0
-- flush
-- SeatCalls.delete [new, new empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.delete [same, same empty, changed, changed empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.delete [loaded, loaded changed]
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteAll [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0
-- flush
delete from seat where guest_id=? and plan_id=?
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteAll [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0
-- flush
-- SeatCalls.deleteAllById [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
delete from seat where guest_id=? and plan_id=?
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteAllById [loaded]
-- flush
delete from seat where guest_id=? and plan_id=?
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteAllById [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?),(?,?))
-- flush
-- SeatCalls.deleteAllInBatch [there, there empty, gone]
delete from seat s1_0
-- flush
-- SeatCalls.deleteById [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteById [loaded]
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteById [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.deleteByName [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where s1_0.name=?
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteByName [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where s1_0.name=?
-- flush
-- SeatCalls.deleteThese [new, new empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.deleteThese [same, same empty, changed, changed empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
delete from seat where guest_id=? and plan_id=?
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteThese [loaded, loaded changed]
-- flush
delete from seat where guest_id=? and plan_id=?
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.deleteTheseInBatch [new, new empty, same, same empty, changed, changed empty, loaded, gone, unread]
delete from seat s1_0 where (s1_0.guest_id,s1_0.plan_id)=(?,?) or (s1_0.guest_id,s1_0.plan_id)=(?,?)
-- flush
-- SeatCalls.deleteTheseInBatch [loaded changed]
update seat set name=? where guest_id=? and plan_id=?
update seat set name=? where guest_id=? and plan_id=?
delete from seat s1_0 where (s1_0.guest_id,s1_0.plan_id)=(?,?) or (s1_0.guest_id,s1_0.plan_id)=(?,?)
-- flush
-- SeatCalls.dropByName [there, there empty, gone]
delete from seat s1_0 where s1_0.name=?
-- flush
-- SeatCalls.existsById [there, there empty, loaded, gone]
select count(*) from seat s1_0 where (s1_0.guest_id,s1_0.plan_id)=(?,?)
-- flush
-- SeatCalls.find [there, there empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.find [loaded]
-- flush
-- SeatCalls.findAll [there, there empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0
-- flush
-- SeatCalls.findAllById [there, there empty, loaded, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?),(?,?))
-- flush
-- SeatCalls.findAllSorted [there, there empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 order by s1_0.name
-- flush
-- SeatCalls.findAndDelete [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.findAndDelete [loaded]
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.findAndDelete [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- fails with NoSuchElementException
-- SeatCalls.findAndSave [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.findAndSave [loaded]
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.findAndSave [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- fails with NoSuchElementException
-- SeatCalls.findById [there, there empty, gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.findById [loaded]
-- flush
-- SeatCalls.findPage [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 offset ? rows fetch first ? rows only
select count(*) from seat s1_0
-- flush
-- SeatCalls.findPage [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 offset ? rows fetch first ? rows only
-- flush
-- SeatCalls.findTwice [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.findTwice [loaded]
-- flush
-- SeatCalls.findTwice [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.getReference [there, there empty, loaded, gone]
-- flush
-- SeatCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- SeatCalls.merge [new, new empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.merge [same, same empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.merge [changed, changed empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.merge [loaded]
-- flush
-- SeatCalls.merge [loaded changed]
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.merge [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- SeatCalls.persist [new, new empty]
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.persist [same, same empty, changed, changed empty]
-- flush
insert into guest (id) values (?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- SeatCalls.persist [loaded]
-- flush
-- SeatCalls.persist [loaded changed]
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.persist [gone]
-- flush
insert into guest (id) values (?)
insert into plan (id) values (?)
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.persist [unread]
-- fails with EntityExistsException
-- SeatCalls.remove [new, new empty, gone]
select null,s1_0.guest_id,s1_0.name,s1_0.plan_id from seat s1_0 where s1_0.guest_id=? and s1_0.plan_id=?
-- flush
-- SeatCalls.remove [same, same empty, changed, changed empty, unread]
select null,s1_0.guest_id,s1_0.name,s1_0.plan_id from seat s1_0 where s1_0.guest_id=? and s1_0.plan_id=?
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.remove [loaded, loaded changed]
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.removeByName [there, there empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where s1_0.name=?
-- flush
delete from seat where guest_id=? and plan_id=?
-- SeatCalls.removeByName [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where s1_0.name=?
-- flush
-- SeatCalls.save [new, new empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.save [same, same empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.save [changed, changed empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.save [loaded]
-- flush
-- SeatCalls.save [loaded changed]
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.save [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- SeatCalls.saveAll [new, new empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.saveAll [same, same empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.saveAll [changed, changed empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
update seat set name=? where guest_id=? and plan_id=?
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.saveAll [loaded]
-- flush
-- SeatCalls.saveAll [loaded changed]
-- flush
update seat set name=? where guest_id=? and plan_id=?
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.saveAll [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- SeatCalls.saveAndFlush [new, new empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- flush
-- SeatCalls.saveAndFlush [same, same empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.saveAndFlush [changed, changed empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
update seat set name=? where guest_id=? and plan_id=?
-- flush
-- SeatCalls.saveAndFlush [loaded]
-- flush
-- SeatCalls.saveAndFlush [loaded changed]
update seat set name=? where guest_id=? and plan_id=?
-- flush
-- SeatCalls.saveAndFlush [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- fails with ConstraintViolationException
-- SeatCalls.saveTwice [new]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- SeatCalls.saveTwice [new empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- fails with EntityExistsException
-- SeatCalls.saveTwice [same, same empty, unread]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
-- SeatCalls.saveTwice [changed, changed empty]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.saveTwice [loaded]
-- flush
-- SeatCalls.saveTwice [loaded changed]
-- flush
update seat set name=? where guest_id=? and plan_id=?
-- SeatCalls.saveTwice [gone]
select s1_0.guest_id,s1_0.plan_id,s1_0.name from seat s1_0 where (s1_0.guest_id,s1_0.plan_id) in ((?,?))
-- flush
insert into seat (name,guest_id,plan_id) values (?,?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- BillCalls.count [there, there empty, gone]
select count(*) from bill b1_0
-- flush
-- BillCalls.delete [new, new empty]
-- flush
-- BillCalls.delete [same, changed, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.delete [same empty, changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.delete [loaded, loaded changed]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.delete [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.deleteAll [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteAll [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.deleteAll [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id
-- flush
-- BillCalls.deleteAllById [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteAllById [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.deleteAllById [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteAllById [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
with id_cte (id) as materialized (select b1_0.id from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id in (?,?)),delete_cte_monthly_bill (id) as (delete from monthly_bill b1_1 where b1_1.id in (select id.id from id_cte id) returning id),delete_cte_once_bill (id) as (delete from once_bill b1_2 where b1_2.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill b1_0 where b1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- BillCalls.deleteAllInBatch [there, there empty, gone]
with id_cte (id) as materialized (select b1_0.id from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id),delete_cte_monthly_bill (id) as (delete from monthly_bill b1_1 where b1_1.id in (select id.id from id_cte id) returning id),delete_cte_once_bill (id) as (delete from once_bill b1_2 where b1_2.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill b1_0 where b1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- BillCalls.deleteById [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteById [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.deleteById [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteById [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.deleteByName [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteByName [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.deleteByName [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
-- BillCalls.deleteThese [new, new empty]
-- flush
-- BillCalls.deleteThese [same, changed, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteThese [same empty, changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.deleteThese [loaded, loaded changed]
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.deleteThese [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- BillCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
with id_cte (id) as materialized (select b1_0.id from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=? or b1_0.id=?),delete_cte_monthly_bill (id) as (delete from monthly_bill b1_1 where b1_1.id in (select id.id from id_cte id) returning id),delete_cte_once_bill (id) as (delete from once_bill b1_2 where b1_2.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill b1_0 where b1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- BillCalls.deleteTheseInBatch [loaded changed]
update bill set name=? where id=?
update bill set name=? where id=?
with id_cte (id) as materialized (select b1_0.id from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=? or b1_0.id=?),delete_cte_monthly_bill (id) as (delete from monthly_bill b1_1 where b1_1.id in (select id.id from id_cte id) returning id),delete_cte_once_bill (id) as (delete from once_bill b1_2 where b1_2.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill b1_0 where b1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- BillCalls.dropByName [there, there empty, gone]
with id_cte (id) as materialized (select b1_0.id from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?),delete_cte_monthly_bill (id) as (delete from monthly_bill b1_1 where b1_1.id in (select id.id from id_cte id) returning id),delete_cte_once_bill (id) as (delete from once_bill b1_2 where b1_2.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill b1_0 where b1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- BillCalls.existsById [there, there empty, loaded, gone]
select count(*) from bill b1_0 where b1_0.id=?
-- flush
-- BillCalls.find [there, there empty, gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.find [loaded]
-- flush
-- BillCalls.findAll [there, there empty, gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id
-- flush
-- BillCalls.findAllById [there, there empty, loaded, gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id in (?,?)
-- flush
-- BillCalls.findAllSorted [there, there empty, gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id order by b1_0.name
-- flush
-- BillCalls.findAndDelete [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.findAndDelete [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.findAndDelete [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.findAndDelete [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- fails with NoSuchElementException
-- BillCalls.findAndSave [there, there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.findAndSave [loaded]
-- flush
update bill set name=? where id=?
-- BillCalls.findAndSave [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- fails with NoSuchElementException
-- BillCalls.findById [there, there empty, gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.findById [loaded]
-- flush
-- BillCalls.findPage [there, there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id offset ? rows fetch first ? rows only
select count(b1_0.id) from bill b1_0
-- flush
-- BillCalls.findPage [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id offset ? rows fetch first ? rows only
-- flush
-- BillCalls.findTwice [there, there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.findTwice [loaded]
-- flush
-- BillCalls.findTwice [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.id=?
-- flush
-- BillCalls.getReference [there, there empty, loaded, gone]
-- flush
-- BillCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- BillCalls.merge [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.merge [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.merge [same, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.merge [same empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
-- BillCalls.merge [changed]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.merge [changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.merge [loaded]
-- flush
-- BillCalls.merge [loaded changed]
-- flush
update bill set name=? where id=?
-- BillCalls.merge [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- BillCalls.persist [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.persist [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- BillCalls.persist [loaded]
-- flush
-- BillCalls.persist [loaded changed]
-- flush
update bill set name=? where id=?
-- BillCalls.remove [new, new empty]
-- flush
-- BillCalls.remove [same, changed, loaded, loaded changed, unread]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.remove [same empty, changed empty]
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.remove [gone]
-- flush
delete from once_bill where id=?
-- fails with StaleObjectStateException
-- BillCalls.removeByName [there]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- BillCalls.removeByName [there empty]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
delete from monthly_bill where id=?
delete from bill where id=?
-- BillCalls.removeByName [gone]
select b1_0.id,b1_0.kind,b1_0.name,b1_1.due,b1_2.paid from bill b1_0 left join monthly_bill b1_1 on b1_0.id=b1_1.id left join once_bill b1_2 on b1_0.id=b1_2.id where b1_0.name=?
-- flush
-- BillCalls.save [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.save [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.save [same, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.save [same empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
-- BillCalls.save [changed]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.save [changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.save [loaded]
-- flush
-- BillCalls.save [loaded changed]
-- flush
update bill set name=? where id=?
-- BillCalls.save [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- BillCalls.saveAll [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.saveAll [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.saveAll [same, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.saveAll [same empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
-- BillCalls.saveAll [changed]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
update bill set name=? where id=?
-- BillCalls.saveAll [changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
update bill set name=? where id=?
update bill set name=? where id=?
-- BillCalls.saveAll [loaded]
-- flush
-- BillCalls.saveAll [loaded changed]
-- flush
update bill set name=? where id=?
update bill set name=? where id=?
-- BillCalls.saveAll [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- BillCalls.saveAndFlush [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.saveAndFlush [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.saveAndFlush [same, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.saveAndFlush [same empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
-- BillCalls.saveAndFlush [changed]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
update bill set name=? where id=?
-- flush
-- BillCalls.saveAndFlush [changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
update bill set name=? where id=?
-- flush
-- BillCalls.saveAndFlush [loaded]
-- flush
-- BillCalls.saveAndFlush [loaded changed]
update bill set name=? where id=?
-- flush
-- BillCalls.saveAndFlush [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- BillCalls.saveTwice [new]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- BillCalls.saveTwice [new empty]
insert into bill (name,kind) values (?,'MonthlyBill')
insert into monthly_bill (due,id) values (?,?)
-- flush
-- BillCalls.saveTwice [same, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- BillCalls.saveTwice [same empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
-- BillCalls.saveTwice [changed]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.saveTwice [changed empty]
select mb1_0.id,mb1_1.name,mb1_0.due from monthly_bill mb1_0 join bill mb1_1 on mb1_0.id=mb1_1.id where mb1_0.id=?
-- flush
update bill set name=? where id=?
-- BillCalls.saveTwice [loaded]
-- flush
-- BillCalls.saveTwice [loaded changed]
-- flush
update bill set name=? where id=?
-- BillCalls.saveTwice [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- OnceBillCalls.count [there, there empty, gone]
select count(*) from once_bill ob1_0
-- flush
-- OnceBillCalls.delete [new, new empty]
-- flush
-- OnceBillCalls.delete [same, same empty, changed, changed empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.delete [loaded, loaded changed]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.delete [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.deleteAll [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteAll [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id
-- flush
-- OnceBillCalls.deleteAllById [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteAllById [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteAllById [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
with id_cte (id) as materialized (select ob1_0.id from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id in (?,?)),delete_cte_once_bill (id) as (delete from once_bill ob1_0 where ob1_0.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill ob1_1 where ob1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- OnceBillCalls.deleteAllInBatch [there, there empty, gone]
with id_cte (id) as materialized (select ob1_0.id from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id),delete_cte_once_bill (id) as (delete from once_bill ob1_0 where ob1_0.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill ob1_1 where ob1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- OnceBillCalls.deleteById [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteById [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteById [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.deleteByName [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_1.name=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteByName [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_1.name=?
-- flush
-- OnceBillCalls.deleteThese [new, new empty]
-- flush
-- OnceBillCalls.deleteThese [same, same empty, changed, changed empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteThese [loaded, loaded changed]
-- flush
delete from once_bill where id=?
delete from bill where id=?
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.deleteThese [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- OnceBillCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
with id_cte (id) as materialized (select ob1_0.id from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=? or ob1_0.id=?),delete_cte_once_bill (id) as (delete from once_bill ob1_0 where ob1_0.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill ob1_1 where ob1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- OnceBillCalls.deleteTheseInBatch [loaded changed]
update bill set name=? where id=?
update once_bill set paid=? where id=?
update bill set name=? where id=?
update once_bill set paid=? where id=?
with id_cte (id) as materialized (select ob1_0.id from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=? or ob1_0.id=?),delete_cte_once_bill (id) as (delete from once_bill ob1_0 where ob1_0.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill ob1_1 where ob1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- OnceBillCalls.dropByName [there, there empty, gone]
with id_cte (id) as materialized (select ob1_0.id from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_1.name=?),delete_cte_once_bill (id) as (delete from once_bill ob1_0 where ob1_0.id in (select id.id from id_cte id) returning id),delete_cte_bill (id) as (delete from bill ob1_1 where ob1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- OnceBillCalls.existsById [there, there empty, loaded, gone]
select count(*) from once_bill ob1_0 where ob1_0.id=?
-- flush
-- OnceBillCalls.find [there, there empty, gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.find [loaded]
-- flush
-- OnceBillCalls.findAll [there, there empty, gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id
-- flush
-- OnceBillCalls.findAllById [there, there empty, loaded, gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id in (?,?)
-- flush
-- OnceBillCalls.findAllSorted [there, there empty, gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id order by ob1_1.name
-- flush
-- OnceBillCalls.findAndDelete [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.findAndDelete [loaded]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.findAndDelete [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with NoSuchElementException
-- OnceBillCalls.findAndSave [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
-- OnceBillCalls.findAndSave [loaded]
-- flush
update bill set name=? where id=?
-- OnceBillCalls.findAndSave [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with NoSuchElementException
-- OnceBillCalls.findById [there, there empty, gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.findById [loaded]
-- flush
-- OnceBillCalls.findPage [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id offset ? rows fetch first ? rows only
select count(ob1_0.id) from once_bill ob1_0
-- flush
-- OnceBillCalls.findPage [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id offset ? rows fetch first ? rows only
-- flush
-- OnceBillCalls.findTwice [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.findTwice [loaded]
-- flush
-- OnceBillCalls.findTwice [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.getReference [there, there empty, loaded, gone]
-- flush
-- OnceBillCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- OnceBillCalls.merge [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.merge [same, same empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.merge [changed, changed empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.merge [loaded]
-- flush
-- OnceBillCalls.merge [loaded changed]
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.merge [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- OnceBillCalls.persist [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- OnceBillCalls.persist [loaded]
-- flush
-- OnceBillCalls.persist [loaded changed]
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.remove [new, new empty]
-- flush
-- OnceBillCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.remove [gone]
-- flush
delete from once_bill where id=?
-- fails with StaleObjectStateException
-- OnceBillCalls.removeByName [there, there empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_1.name=?
-- flush
delete from once_bill where id=?
delete from bill where id=?
-- OnceBillCalls.removeByName [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_1.name=?
-- flush
-- OnceBillCalls.save [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.save [same, same empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.save [changed, changed empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.save [loaded]
-- flush
-- OnceBillCalls.save [loaded changed]
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.save [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- OnceBillCalls.saveAll [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.saveAll [same, same empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.saveAll [changed, changed empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.saveAll [loaded]
-- flush
-- OnceBillCalls.saveAll [loaded changed]
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.saveAll [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- OnceBillCalls.saveAndFlush [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.saveAndFlush [same, same empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.saveAndFlush [changed, changed empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- flush
-- OnceBillCalls.saveAndFlush [loaded]
-- flush
-- OnceBillCalls.saveAndFlush [loaded changed]
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- flush
-- OnceBillCalls.saveAndFlush [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- OnceBillCalls.saveTwice [new, new empty]
insert into bill (name,kind) values (?,'ONCE')
insert into once_bill (paid,id) values (?,?)
-- flush
-- OnceBillCalls.saveTwice [same, same empty, unread]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
-- OnceBillCalls.saveTwice [changed, changed empty]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.saveTwice [loaded]
-- flush
-- OnceBillCalls.saveTwice [loaded changed]
-- flush
update bill set name=? where id=?
update once_bill set paid=? where id=?
-- OnceBillCalls.saveTwice [gone]
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
select ob1_0.id,ob1_1.name,ob1_0.paid from once_bill ob1_0 join bill ob1_1 on ob1_0.id=ob1_1.id where ob1_0.id=?
-- fails with OptimisticLockException
-- ShopInfoCalls.count [there, there empty, gone]
select count(*) from shop_info si1_0
-- flush
-- ShopInfoCalls.delete [new, new empty]
-- flush
-- ShopInfoCalls.delete [same, same empty, changed, changed empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.delete [loaded, loaded changed]
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.delete [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.deleteAll [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0
-- flush
delete from shop_info where id=?
delete from shop_info where id=?
-- ShopInfoCalls.deleteAll [gone]
select si1_0.id,si1_0.name from shop_info si1_0
-- flush
-- ShopInfoCalls.deleteAllById [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
delete from shop_info where id=?
delete from shop_info where id=?
-- ShopInfoCalls.deleteAllById [loaded]
-- flush
delete from shop_info where id=?
delete from shop_info where id=?
-- ShopInfoCalls.deleteAllById [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from shop_info si1_0 where si1_0.id in (?,?)
-- flush
-- ShopInfoCalls.deleteAllInBatch [there, there empty, gone]
delete from shop_info si1_0
-- flush
-- ShopInfoCalls.deleteById [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.deleteById [loaded]
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.deleteById [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.deleteByName [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.name=?
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.deleteByName [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.name=?
-- flush
-- ShopInfoCalls.deleteThese [new, new empty]
-- flush
-- ShopInfoCalls.deleteThese [same, same empty, changed, changed empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
delete from shop_info where id=?
delete from shop_info where id=?
-- ShopInfoCalls.deleteThese [loaded, loaded changed]
-- flush
delete from shop_info where id=?
delete from shop_info where id=?
-- ShopInfoCalls.deleteThese [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ShopInfoCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from shop_info si1_0 where si1_0.id=? or si1_0.id=?
-- flush
-- ShopInfoCalls.deleteTheseInBatch [loaded changed]
update shop_info set name=? where id=?
update shop_info set name=? where id=?
delete from shop_info si1_0 where si1_0.id=? or si1_0.id=?
-- flush
-- ShopInfoCalls.dropByName [there, there empty, gone]
delete from shop_info si1_0 where si1_0.name=?
-- flush
-- ShopInfoCalls.existsById [there, there empty, loaded, gone]
select count(*) from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.find [there, there empty, gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.find [loaded]
-- flush
-- ShopInfoCalls.findAll [there, there empty, gone]
select si1_0.id,si1_0.name from shop_info si1_0
-- flush
-- ShopInfoCalls.findAllById [there, there empty, loaded, gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id in (?,?)
-- flush
-- ShopInfoCalls.findAllSorted [there, there empty, gone]
select si1_0.id,si1_0.name from shop_info si1_0 order by si1_0.name
-- flush
-- ShopInfoCalls.findAndDelete [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.findAndDelete [loaded]
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.findAndDelete [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with NoSuchElementException
-- ShopInfoCalls.findAndSave [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.findAndSave [loaded]
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.findAndSave [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with NoSuchElementException
-- ShopInfoCalls.findById [there, there empty, gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.findById [loaded]
-- flush
-- ShopInfoCalls.findPage [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 offset ? rows fetch first ? rows only
select count(si1_0.id) from shop_info si1_0
-- flush
-- ShopInfoCalls.findPage [gone]
select si1_0.id,si1_0.name from shop_info si1_0 offset ? rows fetch first ? rows only
-- flush
-- ShopInfoCalls.findTwice [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.findTwice [loaded]
-- flush
-- ShopInfoCalls.findTwice [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ShopInfoCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ShopInfoCalls.merge [new, new empty]
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.merge [same, same empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.merge [changed, changed empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.merge [loaded]
-- flush
-- ShopInfoCalls.merge [loaded changed]
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.merge [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with OptimisticLockException
-- ShopInfoCalls.persist [new, new empty]
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- ShopInfoCalls.persist [loaded]
-- flush
-- ShopInfoCalls.persist [loaded changed]
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.remove [new, new empty]
-- flush
-- ShopInfoCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.remove [gone]
-- flush
delete from shop_info where id=?
-- fails with StaleObjectStateException
-- ShopInfoCalls.removeByName [there, there empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.name=?
-- flush
delete from shop_info where id=?
-- ShopInfoCalls.removeByName [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.name=?
-- flush
-- ShopInfoCalls.save [new, new empty]
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.save [same, same empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.save [changed, changed empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.save [loaded]
-- flush
-- ShopInfoCalls.save [loaded changed]
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.save [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with OptimisticLockException
-- ShopInfoCalls.saveAll [new, new empty]
insert into shop_info (name) values (?)
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.saveAll [same, same empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.saveAll [changed, changed empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
update shop_info set name=? where id=?
update shop_info set name=? where id=?
-- ShopInfoCalls.saveAll [loaded]
-- flush
-- ShopInfoCalls.saveAll [loaded changed]
-- flush
update shop_info set name=? where id=?
update shop_info set name=? where id=?
-- ShopInfoCalls.saveAll [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with OptimisticLockException
-- ShopInfoCalls.saveAndFlush [new, new empty]
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.saveAndFlush [same, same empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.saveAndFlush [changed, changed empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
update shop_info set name=? where id=?
-- flush
-- ShopInfoCalls.saveAndFlush [loaded]
-- flush
-- ShopInfoCalls.saveAndFlush [loaded changed]
update shop_info set name=? where id=?
-- flush
-- ShopInfoCalls.saveAndFlush [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with OptimisticLockException
-- ShopInfoCalls.saveTwice [new, new empty]
insert into shop_info (name) values (?)
-- flush
-- ShopInfoCalls.saveTwice [same, same empty, unread]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
-- ShopInfoCalls.saveTwice [changed, changed empty]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.saveTwice [loaded]
-- flush
-- ShopInfoCalls.saveTwice [loaded changed]
-- flush
update shop_info set name=? where id=?
-- ShopInfoCalls.saveTwice [gone]
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
select si1_0.id,si1_0.name from shop_info si1_0 where si1_0.id=?
-- fails with OptimisticLockException
-- RuleCalls.count [there, there empty, gone]
select count(*) from rule r1_0
-- flush
-- RuleCalls.delete [new, new empty]
-- flush
-- RuleCalls.delete [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
delete from rule where id=?
-- RuleCalls.delete [loaded, loaded changed]
-- flush
delete from rule where id=?
-- RuleCalls.delete [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.deleteAll [there, there empty]
select r1_0.id,r1_0.name from rule r1_0
-- flush
delete from rule where id=?
delete from rule where id=?
-- RuleCalls.deleteAll [gone]
select r1_0.id,r1_0.name from rule r1_0
-- flush
-- RuleCalls.deleteAllById [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
delete from rule where id=?
delete from rule where id=?
-- RuleCalls.deleteAllById [loaded]
-- flush
delete from rule where id=?
delete from rule where id=?
-- RuleCalls.deleteAllById [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from rule r1_0 where r1_0.id in (?,?)
-- flush
-- RuleCalls.deleteAllInBatch [there, there empty, gone]
delete from rule r1_0
-- flush
-- RuleCalls.deleteById [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
delete from rule where id=?
-- RuleCalls.deleteById [loaded]
-- flush
delete from rule where id=?
-- RuleCalls.deleteById [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.deleteByName [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.name=?
-- flush
delete from rule where id=?
-- RuleCalls.deleteByName [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.name=?
-- flush
-- RuleCalls.deleteThese [new, new empty]
-- flush
-- RuleCalls.deleteThese [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
delete from rule where id=?
delete from rule where id=?
-- RuleCalls.deleteThese [loaded, loaded changed]
-- flush
delete from rule where id=?
delete from rule where id=?
-- RuleCalls.deleteThese [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- RuleCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, loaded changed, gone, unread]
delete from rule r1_0 where r1_0.id=? or r1_0.id=?
-- flush
-- RuleCalls.dropByName [there, there empty, gone]
delete from rule r1_0 where r1_0.name=?
-- flush
-- RuleCalls.existsById [there, there empty, loaded, gone]
select count(*) from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.find [there, there empty, gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.find [loaded]
-- flush
-- RuleCalls.findAll [there, there empty, gone]
select r1_0.id,r1_0.name from rule r1_0
-- flush
-- RuleCalls.findAllById [there, there empty, loaded, gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id in (?,?)
-- flush
-- RuleCalls.findAllSorted [there, there empty, gone]
select r1_0.id,r1_0.name from rule r1_0 order by r1_0.name
-- flush
-- RuleCalls.findAndDelete [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
delete from rule where id=?
-- RuleCalls.findAndDelete [loaded]
-- flush
delete from rule where id=?
-- RuleCalls.findAndDelete [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with NoSuchElementException
-- RuleCalls.findAndSave [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.findAndSave [loaded]
-- flush
-- RuleCalls.findAndSave [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with NoSuchElementException
-- RuleCalls.findById [there, there empty, gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.findById [loaded]
-- flush
-- RuleCalls.findPage [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 offset ? rows fetch first ? rows only
select count(r1_0.id) from rule r1_0
-- flush
-- RuleCalls.findPage [gone]
select r1_0.id,r1_0.name from rule r1_0 offset ? rows fetch first ? rows only
-- flush
-- RuleCalls.findTwice [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.findTwice [loaded]
-- flush
-- RuleCalls.findTwice [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.getReference [there, there empty, loaded, gone]
-- flush
-- RuleCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- RuleCalls.merge [new, new empty]
insert into rule (name) values (?)
-- flush
-- RuleCalls.merge [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.merge [loaded, loaded changed]
-- flush
-- RuleCalls.merge [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RuleCalls.persist [new, new empty]
insert into rule (name) values (?)
-- flush
-- RuleCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- RuleCalls.persist [loaded, loaded changed]
-- flush
-- RuleCalls.remove [new, new empty]
-- flush
-- RuleCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from rule where id=?
-- RuleCalls.remove [gone]
-- flush
delete from rule where id=?
-- fails with StaleObjectStateException
-- RuleCalls.removeByName [there, there empty]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.name=?
-- flush
delete from rule where id=?
-- RuleCalls.removeByName [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.name=?
-- flush
-- RuleCalls.save [new, new empty]
insert into rule (name) values (?)
-- flush
-- RuleCalls.save [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.save [loaded, loaded changed]
-- flush
-- RuleCalls.save [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RuleCalls.saveAll [new, new empty]
insert into rule (name) values (?)
insert into rule (name) values (?)
-- flush
-- RuleCalls.saveAll [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.saveAll [loaded, loaded changed]
-- flush
-- RuleCalls.saveAll [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RuleCalls.saveAndFlush [new, new empty]
insert into rule (name) values (?)
-- flush
-- RuleCalls.saveAndFlush [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.saveAndFlush [loaded, loaded changed]
-- flush
-- RuleCalls.saveAndFlush [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RuleCalls.saveTwice [new, new empty]
insert into rule (name) values (?)
-- flush
-- RuleCalls.saveTwice [same, same empty, changed, changed empty, unread]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- flush
-- RuleCalls.saveTwice [loaded, loaded changed]
-- flush
-- RuleCalls.saveTwice [gone]
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rule r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.count [there, there empty, gone]
select count(*) from shirt s1_0
-- flush
-- ShirtCalls.delete [new, new empty]
-- flush
-- ShirtCalls.delete [same, changed, replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.delete [same empty, changed empty, replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt where id=?
-- ShirtCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.delete [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.delete [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.delete [loaded replaced empty]
-- flush
delete from shirt where id=?
-- ShirtCalls.deleteAll [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteAll [gone]
select s1_0.id,s1_0.name from shirt s1_0
-- flush
-- ShirtCalls.deleteAllById [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteAllById [loaded]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteAllById [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.id in (?,?))
delete from shirt s1_0 where s1_0.id in (?,?)
-- flush
-- ShirtCalls.deleteAllInBatch [there, there empty, gone]
delete from shirt_colors to_delete_
delete from shirt s1_0
-- flush
-- ShirtCalls.deleteById [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.deleteById [loaded]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.deleteById [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.deleteByName [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.name=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.deleteByName [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.name=?
-- flush
-- ShirtCalls.deleteThese [new, new empty]
-- flush
-- ShirtCalls.deleteThese [same, changed, replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteThese [same empty, changed empty, replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteThese [loaded, loaded changed, loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteThese [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.deleteThese [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteThese [loaded replaced empty]
-- flush
delete from shirt where id=?
delete from shirt where id=?
-- ShirtCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ShirtCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.id=? or s1_0.id=?)
delete from shirt s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- ShirtCalls.deleteTheseInBatch [loaded changed]
update shirt set name=? where id=?
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.id=? or s1_0.id=?)
delete from shirt s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- ShirtCalls.deleteTheseInBatch [loaded replaced]
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.id=? or s1_0.id=?)
delete from shirt s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- ShirtCalls.deleteTheseInBatch [loaded replaced empty]
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.id=? or s1_0.id=?)
delete from shirt s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- ShirtCalls.dropByName [there, there empty, gone]
delete from shirt_colors to_delete_ where to_delete_.shirt_id in (select s1_0.id from shirt s1_0 where s1_0.name=?)
delete from shirt s1_0 where s1_0.name=?
-- flush
-- ShirtCalls.existsById [there, there empty, loaded, gone]
select count(*) from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.find [there, there empty, gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.find [loaded]
-- flush
-- ShirtCalls.findAll [there, there empty, gone]
select s1_0.id,s1_0.name from shirt s1_0
-- flush
-- ShirtCalls.findAllById [there, there empty, loaded, gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id in (?,?)
-- flush
-- ShirtCalls.findAllSorted [there, there empty, gone]
select s1_0.id,s1_0.name from shirt s1_0 order by s1_0.name
-- flush
-- ShirtCalls.findAndDelete [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.findAndDelete [loaded]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.findAndDelete [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- ShirtCalls.findAndSave [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
update shirt set name=? where id=?
-- ShirtCalls.findAndSave [loaded]
-- flush
update shirt set name=? where id=?
-- ShirtCalls.findAndSave [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- ShirtCalls.findById [there, there empty, gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.findById [loaded]
-- flush
-- ShirtCalls.findPage [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 offset ? rows fetch first ? rows only
select count(s1_0.id) from shirt s1_0
-- flush
-- ShirtCalls.findPage [gone]
select s1_0.id,s1_0.name from shirt s1_0 offset ? rows fetch first ? rows only
-- flush
-- ShirtCalls.findTwice [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.findTwice [loaded]
-- flush
-- ShirtCalls.findTwice [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ShirtCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ShirtCalls.merge [new]
insert into shirt (name) values (?)
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [new empty]
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.merge [same, same empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
-- ShirtCalls.merge [changed]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [changed empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [loaded]
-- flush
-- ShirtCalls.merge [loaded changed]
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.merge [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.merge [replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.merge [loaded replaced empty]
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.persist [new]
insert into shirt (name) values (?)
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.persist [new empty]
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- ShirtCalls.persist [loaded]
-- flush
-- ShirtCalls.persist [loaded changed]
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.persist [loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.persist [loaded replaced empty]
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.remove [new, new empty]
-- flush
-- ShirtCalls.remove [same, changed, loaded, loaded changed, unread, replaced, replaced empty, loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.remove [same empty, changed empty, loaded replaced empty]
-- flush
delete from shirt where id=?
-- ShirtCalls.remove [gone]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- fails with StaleObjectStateException
-- ShirtCalls.removeByName [there, there empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.name=?
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt where id=?
-- ShirtCalls.removeByName [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.name=?
-- flush
-- ShirtCalls.save [new]
insert into shirt (name) values (?)
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [new empty]
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.save [same, same empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
-- ShirtCalls.save [changed]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [changed empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [loaded]
-- flush
-- ShirtCalls.save [loaded changed]
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.save [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.save [replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.save [loaded replaced empty]
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [new]
insert into shirt (name) values (?)
insert into shirt (name) values (?)
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [new empty]
insert into shirt (name) values (?)
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.saveAll [same, same empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
-- ShirtCalls.saveAll [changed]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [changed empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
update shirt set name=? where id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [loaded]
-- flush
-- ShirtCalls.saveAll [loaded changed]
-- flush
update shirt set name=? where id=?
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.saveAll [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.saveAll [replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAll [loaded replaced empty]
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveAndFlush [new]
insert into shirt (name) values (?)
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [new empty]
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.saveAndFlush [same, same empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
-- ShirtCalls.saveAndFlush [changed]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [changed empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
update shirt set name=? where id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [loaded]
-- flush
-- ShirtCalls.saveAndFlush [loaded changed]
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.saveAndFlush [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.saveAndFlush [replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [loaded replaced]
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveAndFlush [loaded replaced empty]
insert into shirt_colors (shirt_id,colors) values (?,?)
-- flush
-- ShirtCalls.saveTwice [new]
insert into shirt (name) values (?)
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [new empty]
insert into shirt (name) values (?)
-- flush
-- ShirtCalls.saveTwice [same, same empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
-- ShirtCalls.saveTwice [changed]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [changed empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
update shirt set name=? where id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [loaded]
-- flush
-- ShirtCalls.saveTwice [loaded changed]
-- flush
update shirt set name=? where id=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [gone]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShirtCalls.saveTwice [unread]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
-- flush
-- ShirtCalls.saveTwice [replaced]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
delete from shirt_colors where shirt_id=? and colors=?
delete from shirt_colors where shirt_id=? and colors=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [replaced empty]
select s1_0.id,s1_0.name from shirt s1_0 where s1_0.id=?
select c1_0.shirt_id,c1_0.colors from shirt_colors c1_0 where c1_0.shirt_id=?
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [loaded replaced]
-- flush
delete from shirt_colors where shirt_id=?
insert into shirt_colors (shirt_id,colors) values (?,?)
-- ShirtCalls.saveTwice [loaded replaced empty]
-- flush
insert into shirt_colors (shirt_id,colors) values (?,?)
-- CoatCalls.count [there, there empty, gone]
select count(*) from coat c1_0
-- flush
-- CoatCalls.delete [new, new empty]
-- flush
-- CoatCalls.delete [same, changed, replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.delete [same empty, changed empty, replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat where id=?
-- CoatCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.delete [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.delete [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.delete [loaded replaced empty]
-- flush
delete from coat where id=?
-- CoatCalls.deleteAll [there, there empty]
select c1_0.id,c1_0.name from coat c1_0
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteAll [gone]
select c1_0.id,c1_0.name from coat c1_0
-- flush
-- CoatCalls.deleteAllById [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteAllById [loaded]
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteAllById [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.id in (?,?))
delete from coat c1_0 where c1_0.id in (?,?)
-- flush
-- CoatCalls.deleteAllInBatch [there, there empty, gone]
delete from coat_sizes to_delete_
delete from coat c1_0
-- flush
-- CoatCalls.deleteById [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.deleteById [loaded]
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.deleteById [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.deleteByName [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.name=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.deleteByName [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.name=?
-- flush
-- CoatCalls.deleteThese [new, new empty]
-- flush
-- CoatCalls.deleteThese [same, changed, replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteThese [same empty, changed empty, replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteThese [loaded, loaded changed, loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteThese [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.deleteThese [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteThese [loaded replaced empty]
-- flush
delete from coat where id=?
delete from coat where id=?
-- CoatCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- CoatCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.id=? or c1_0.id=?)
delete from coat c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CoatCalls.deleteTheseInBatch [loaded changed]
update coat set name=? where id=?
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.id=? or c1_0.id=?)
delete from coat c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CoatCalls.deleteTheseInBatch [loaded replaced]
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.id=? or c1_0.id=?)
delete from coat c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CoatCalls.deleteTheseInBatch [loaded replaced empty]
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.id=? or c1_0.id=?)
delete from coat c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CoatCalls.dropByName [there, there empty, gone]
delete from coat_sizes to_delete_ where to_delete_.coat_id in (select c1_0.id from coat c1_0 where c1_0.name=?)
delete from coat c1_0 where c1_0.name=?
-- flush
-- CoatCalls.existsById [there, there empty, loaded, gone]
select count(*) from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.find [there, there empty, gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.find [loaded]
-- flush
-- CoatCalls.findAll [there, there empty, gone]
select c1_0.id,c1_0.name from coat c1_0
-- flush
-- CoatCalls.findAllById [there, there empty, loaded, gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id in (?,?)
-- flush
-- CoatCalls.findAllSorted [there, there empty, gone]
select c1_0.id,c1_0.name from coat c1_0 order by c1_0.name
-- flush
-- CoatCalls.findAndDelete [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.findAndDelete [loaded]
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.findAndDelete [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CoatCalls.findAndSave [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
update coat set name=? where id=?
-- CoatCalls.findAndSave [loaded]
-- flush
update coat set name=? where id=?
-- CoatCalls.findAndSave [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CoatCalls.findById [there, there empty, gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.findById [loaded]
-- flush
-- CoatCalls.findPage [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 offset ? rows fetch first ? rows only
select count(c1_0.id) from coat c1_0
-- flush
-- CoatCalls.findPage [gone]
select c1_0.id,c1_0.name from coat c1_0 offset ? rows fetch first ? rows only
-- flush
-- CoatCalls.findTwice [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.findTwice [loaded]
-- flush
-- CoatCalls.findTwice [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.getReference [there, there empty, loaded, gone]
-- flush
-- CoatCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- CoatCalls.merge [new]
insert into coat (name) values (?)
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [new empty]
insert into coat (name) values (?)
-- flush
-- CoatCalls.merge [same, same empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
-- CoatCalls.merge [changed]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [changed empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [loaded]
-- flush
-- CoatCalls.merge [loaded changed]
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CoatCalls.merge [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.merge [replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.merge [loaded replaced empty]
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.persist [new]
insert into coat (name) values (?)
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.persist [new empty]
insert into coat (name) values (?)
-- flush
-- CoatCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- CoatCalls.persist [loaded]
-- flush
-- CoatCalls.persist [loaded changed]
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.persist [loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.persist [loaded replaced empty]
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.remove [new, new empty]
-- flush
-- CoatCalls.remove [same, changed, loaded, loaded changed, unread, replaced, replaced empty, loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.remove [same empty, changed empty, loaded replaced empty]
-- flush
delete from coat where id=?
-- CoatCalls.remove [gone]
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- fails with StaleObjectStateException
-- CoatCalls.removeByName [there, there empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.name=?
-- flush
delete from coat_sizes where coat_id=?
delete from coat where id=?
-- CoatCalls.removeByName [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.name=?
-- flush
-- CoatCalls.save [new]
insert into coat (name) values (?)
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [new empty]
insert into coat (name) values (?)
-- flush
-- CoatCalls.save [same, same empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
-- CoatCalls.save [changed]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [changed empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [loaded]
-- flush
-- CoatCalls.save [loaded changed]
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CoatCalls.save [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.save [replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.save [loaded replaced empty]
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [new]
insert into coat (name) values (?)
insert into coat (name) values (?)
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [new empty]
insert into coat (name) values (?)
insert into coat (name) values (?)
-- flush
-- CoatCalls.saveAll [same, same empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
-- CoatCalls.saveAll [changed]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [changed empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
update coat set name=? where id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [loaded]
-- flush
-- CoatCalls.saveAll [loaded changed]
-- flush
update coat set name=? where id=?
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CoatCalls.saveAll [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.saveAll [replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAll [loaded replaced empty]
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveAndFlush [new]
insert into coat (name) values (?)
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [new empty]
insert into coat (name) values (?)
-- flush
-- CoatCalls.saveAndFlush [same, same empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
-- CoatCalls.saveAndFlush [changed]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [changed empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
update coat set name=? where id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [loaded]
-- flush
-- CoatCalls.saveAndFlush [loaded changed]
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CoatCalls.saveAndFlush [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.saveAndFlush [replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [loaded replaced]
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveAndFlush [loaded replaced empty]
insert into coat_sizes (coat_id,sizes) values (?,?)
-- flush
-- CoatCalls.saveTwice [new]
insert into coat (name) values (?)
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [new empty]
insert into coat (name) values (?)
-- flush
-- CoatCalls.saveTwice [same, same empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
-- CoatCalls.saveTwice [changed]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [changed empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
update coat set name=? where id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [loaded]
-- flush
-- CoatCalls.saveTwice [loaded changed]
-- flush
update coat set name=? where id=?
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [gone]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CoatCalls.saveTwice [unread]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
-- flush
-- CoatCalls.saveTwice [replaced]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [replaced empty]
select c1_0.id,c1_0.name from coat c1_0 where c1_0.id=?
select s1_0.coat_id,s1_0.sizes from coat_sizes s1_0 where s1_0.coat_id=?
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [loaded replaced]
-- flush
delete from coat_sizes where coat_id=?
insert into coat_sizes (coat_id,sizes) values (?,?)
-- CoatCalls.saveTwice [loaded replaced empty]
-- flush
insert into coat_sizes (coat_id,sizes) values (?,?)
-- WriterCalls.count [there, there empty, gone]
select count(*) from writer w1_0
-- flush
-- WriterCalls.delete [new, new empty]
-- flush
-- WriterCalls.delete [same, changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.delete [same empty, changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- WriterCalls.delete [loaded, loaded changed]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.delete [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.delete [unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteAll [there]
select w1_0.id,w1_0.name from writer w1_0
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteAll [there empty]
select w1_0.id,w1_0.name from writer w1_0
-- flush
delete from writer where id=?
delete from writer where id=?
-- WriterCalls.deleteAll [gone]
select w1_0.id,w1_0.name from writer w1_0
-- flush
-- WriterCalls.deleteAllById [there]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteAllById [there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
delete from writer where id=?
-- WriterCalls.deleteAllById [loaded]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteAllById [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from book_writer to_delete_ where to_delete_.writers_id in (select w1_0.id from writer w1_0 where w1_0.id in (?,?))
delete from writer w1_0 where w1_0.id in (?,?)
-- flush
-- WriterCalls.deleteAllInBatch [there, there empty, gone]
delete from book_writer to_delete_
delete from writer w1_0
-- flush
-- WriterCalls.deleteById [there]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteById [there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- WriterCalls.deleteById [loaded]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteById [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.deleteByName [there]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteByName [there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
delete from writer where id=?
-- WriterCalls.deleteByName [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
-- WriterCalls.deleteThese [new, new empty]
-- flush
-- WriterCalls.deleteThese [same, changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteThese [same empty, changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
delete from writer where id=?
-- WriterCalls.deleteThese [loaded, loaded changed]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteThese [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.deleteThese [unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- WriterCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from book_writer to_delete_ where to_delete_.writers_id in (select w1_0.id from writer w1_0 where w1_0.id=? or w1_0.id=?)
delete from writer w1_0 where w1_0.id=? or w1_0.id=?
-- flush
-- WriterCalls.deleteTheseInBatch [loaded changed]
update writer set name=? where id=?
update writer set name=? where id=?
delete from book_writer to_delete_ where to_delete_.writers_id in (select w1_0.id from writer w1_0 where w1_0.id=? or w1_0.id=?)
delete from writer w1_0 where w1_0.id=? or w1_0.id=?
-- flush
-- WriterCalls.dropByName [there, there empty, gone]
delete from book_writer to_delete_ where to_delete_.writers_id in (select w1_0.id from writer w1_0 where w1_0.name=?)
delete from writer w1_0 where w1_0.name=?
-- flush
-- WriterCalls.existsById [there, there empty, loaded, gone]
select count(*) from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.find [there, there empty, gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.find [loaded]
-- flush
-- WriterCalls.findAll [there, there empty, gone]
select w1_0.id,w1_0.name from writer w1_0
-- flush
-- WriterCalls.findAllById [there, there empty, loaded, gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id in (?,?)
-- flush
-- WriterCalls.findAllSorted [there, there empty, gone]
select w1_0.id,w1_0.name from writer w1_0 order by w1_0.name
-- flush
-- WriterCalls.findAndDelete [there]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.findAndDelete [there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from writer where id=?
-- WriterCalls.findAndDelete [loaded]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.findAndDelete [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with NoSuchElementException
-- WriterCalls.findAndSave [there, there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.findAndSave [loaded]
-- flush
update writer set name=? where id=?
-- WriterCalls.findAndSave [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with NoSuchElementException
-- WriterCalls.findById [there, there empty, gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.findById [loaded]
-- flush
-- WriterCalls.findPage [there, there empty]
select w1_0.id,w1_0.name from writer w1_0 offset ? rows fetch first ? rows only
select count(w1_0.id) from writer w1_0
-- flush
-- WriterCalls.findPage [gone]
select w1_0.id,w1_0.name from writer w1_0 offset ? rows fetch first ? rows only
-- flush
-- WriterCalls.findTwice [there, there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.findTwice [loaded]
-- flush
-- WriterCalls.findTwice [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.getReference [there, there empty, loaded, gone]
-- flush
-- WriterCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- WriterCalls.merge [new, new empty]
insert into writer (name) values (?)
-- flush
-- WriterCalls.merge [same]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
-- WriterCalls.merge [same empty, unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.merge [changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.merge [changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.merge [loaded]
-- flush
-- WriterCalls.merge [loaded changed]
-- flush
update writer set name=? where id=?
-- WriterCalls.merge [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WriterCalls.persist [new, new empty]
insert into writer (name) values (?)
-- flush
-- WriterCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- WriterCalls.persist [loaded]
-- flush
-- WriterCalls.persist [loaded changed]
-- flush
update writer set name=? where id=?
-- WriterCalls.remove [new, new empty]
-- flush
-- WriterCalls.remove [same, changed, loaded, loaded changed, unread]
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.remove [same empty, changed empty]
-- flush
delete from writer where id=?
-- WriterCalls.remove [gone]
-- flush
delete from writer where id=?
-- fails with StaleObjectStateException
-- WriterCalls.removeByName [there]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
delete from writer where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- WriterCalls.removeByName [there empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
delete from writer where id=?
-- WriterCalls.removeByName [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.name=?
-- flush
-- WriterCalls.save [new, new empty]
insert into writer (name) values (?)
-- flush
-- WriterCalls.save [same]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
-- WriterCalls.save [same empty, unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.save [changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.save [changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.save [loaded]
-- flush
-- WriterCalls.save [loaded changed]
-- flush
update writer set name=? where id=?
-- WriterCalls.save [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WriterCalls.saveAll [new, new empty]
insert into writer (name) values (?)
insert into writer (name) values (?)
-- flush
-- WriterCalls.saveAll [same]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
-- WriterCalls.saveAll [same empty, unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.saveAll [changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
update writer set name=? where id=?
update writer set name=? where id=?
-- WriterCalls.saveAll [changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
update writer set name=? where id=?
update writer set name=? where id=?
-- WriterCalls.saveAll [loaded]
-- flush
-- WriterCalls.saveAll [loaded changed]
-- flush
update writer set name=? where id=?
update writer set name=? where id=?
-- WriterCalls.saveAll [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WriterCalls.saveAndFlush [new, new empty]
insert into writer (name) values (?)
-- flush
-- WriterCalls.saveAndFlush [same]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
-- WriterCalls.saveAndFlush [same empty, unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.saveAndFlush [changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
update writer set name=? where id=?
-- flush
-- WriterCalls.saveAndFlush [changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
update writer set name=? where id=?
-- flush
-- WriterCalls.saveAndFlush [loaded]
-- flush
-- WriterCalls.saveAndFlush [loaded changed]
update writer set name=? where id=?
-- flush
-- WriterCalls.saveAndFlush [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- WriterCalls.saveTwice [new, new empty]
insert into writer (name) values (?)
-- flush
-- WriterCalls.saveTwice [same]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
-- WriterCalls.saveTwice [same empty, unread]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
-- WriterCalls.saveTwice [changed]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.writers_id,b1_1.id,b1_1.name from book_writer b1_0 join book b1_1 on b1_1.id=b1_0.books_id where b1_0.writers_id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.saveTwice [changed empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
update writer set name=? where id=?
-- WriterCalls.saveTwice [loaded]
-- flush
-- WriterCalls.saveTwice [loaded changed]
-- flush
update writer set name=? where id=?
-- WriterCalls.saveTwice [gone]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.count [there, there empty, gone]
select count(*) from book b1_0
-- flush
-- BookCalls.delete [new, new empty]
-- flush
-- BookCalls.delete [same, changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.delete [same empty, changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
delete from book where id=?
-- BookCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.delete [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.delete [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.delete [replaced]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.delete [replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from book where id=?
-- BookCalls.delete [loaded replaced empty]
-- flush
delete from book where id=?
-- BookCalls.deleteAll [there, there empty]
select b1_0.id,b1_0.name from book b1_0
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteAll [gone]
select b1_0.id,b1_0.name from book b1_0
-- flush
-- BookCalls.deleteAllById [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteAllById [loaded]
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteAllById [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from book_writer to_delete_ where to_delete_.books_id in (select b1_0.id from book b1_0 where b1_0.id in (?,?))
delete from book b1_0 where b1_0.id in (?,?)
-- flush
-- BookCalls.deleteAllInBatch [there, there empty, gone]
delete from book_writer to_delete_
delete from book b1_0
-- flush
-- BookCalls.deleteById [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.deleteById [loaded]
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.deleteById [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.deleteByName [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.name=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.deleteByName [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.name=?
-- flush
-- BookCalls.deleteThese [new, new empty]
-- flush
-- BookCalls.deleteThese [same, changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [same empty, changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [loaded, loaded changed, loaded replaced]
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.deleteThese [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [replaced]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book_writer where books_id=?
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteThese [loaded replaced empty]
-- flush
delete from book where id=?
delete from book where id=?
-- BookCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- BookCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from book_writer to_delete_ where to_delete_.books_id in (select b1_0.id from book b1_0 where b1_0.id=? or b1_0.id=?)
delete from book b1_0 where b1_0.id=? or b1_0.id=?
-- flush
-- BookCalls.deleteTheseInBatch [loaded changed]
update book set name=? where id=?
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
delete from book_writer where books_id=? and writers_id=?
delete from book_writer to_delete_ where to_delete_.books_id in (select b1_0.id from book b1_0 where b1_0.id=? or b1_0.id=?)
delete from book b1_0 where b1_0.id=? or b1_0.id=?
-- flush
-- BookCalls.deleteTheseInBatch [loaded replaced, loaded replaced empty]
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
delete from book_writer to_delete_ where to_delete_.books_id in (select b1_0.id from book b1_0 where b1_0.id=? or b1_0.id=?)
delete from book b1_0 where b1_0.id=? or b1_0.id=?
-- flush
-- BookCalls.dropByName [there, there empty, gone]
delete from book_writer to_delete_ where to_delete_.books_id in (select b1_0.id from book b1_0 where b1_0.name=?)
delete from book b1_0 where b1_0.name=?
-- flush
-- BookCalls.existsById [there, there empty, loaded, gone]
select count(*) from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.find [there, there empty, gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.find [loaded]
-- flush
-- BookCalls.findAll [there, there empty, gone]
select b1_0.id,b1_0.name from book b1_0
-- flush
-- BookCalls.findAllById [there, there empty, loaded, gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id in (?,?)
-- flush
-- BookCalls.findAllSorted [there, there empty, gone]
select b1_0.id,b1_0.name from book b1_0 order by b1_0.name
-- flush
-- BookCalls.findAndDelete [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.findAndDelete [loaded]
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.findAndDelete [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with NoSuchElementException
-- BookCalls.findAndSave [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
update book set name=? where id=?
-- BookCalls.findAndSave [loaded]
-- flush
update book set name=? where id=?
-- BookCalls.findAndSave [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with NoSuchElementException
-- BookCalls.findById [there, there empty, gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.findById [loaded]
-- flush
-- BookCalls.findPage [there, there empty]
select b1_0.id,b1_0.name from book b1_0 offset ? rows fetch first ? rows only
select count(b1_0.id) from book b1_0
-- flush
-- BookCalls.findPage [gone]
select b1_0.id,b1_0.name from book b1_0 offset ? rows fetch first ? rows only
-- flush
-- BookCalls.findTwice [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.findTwice [loaded]
-- flush
-- BookCalls.findTwice [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.getReference [there, there empty, loaded, gone]
-- flush
-- BookCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- BookCalls.merge [new]
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.merge [new empty]
insert into book (name) values (?)
-- flush
-- BookCalls.merge [same, same empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
-- BookCalls.merge [changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.merge [changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
-- BookCalls.merge [loaded]
-- flush
-- BookCalls.merge [loaded changed]
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.merge [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.merge [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.merge [replaced, replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.merge [loaded replaced, loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.persist [new]
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.persist [new empty]
insert into book (name) values (?)
-- flush
-- BookCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- BookCalls.persist [loaded]
-- flush
-- BookCalls.persist [loaded changed]
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.persist [loaded replaced, loaded replaced empty]
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.remove [new, new empty]
-- flush
-- BookCalls.remove [same, changed, loaded, loaded changed, unread, replaced, loaded replaced]
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.remove [same empty, changed empty, replaced empty, loaded replaced empty]
-- flush
delete from book where id=?
-- BookCalls.remove [gone]
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- fails with StaleObjectStateException
-- BookCalls.removeByName [there, there empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.name=?
-- flush
delete from book_writer where books_id=?
delete from book where id=?
-- BookCalls.removeByName [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.name=?
-- flush
-- BookCalls.save [new]
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.save [new empty]
insert into book (name) values (?)
-- flush
-- BookCalls.save [same, same empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
-- BookCalls.save [changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.save [changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
-- BookCalls.save [loaded]
-- flush
-- BookCalls.save [loaded changed]
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.save [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.save [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.save [replaced, replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.save [loaded replaced, loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveAll [new]
insert into book (name) values (?)
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveAll [new empty]
insert into book (name) values (?)
insert into book (name) values (?)
-- flush
-- BookCalls.saveAll [same, same empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
-- BookCalls.saveAll [changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.saveAll [changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
update book set name=? where id=?
-- BookCalls.saveAll [loaded]
-- flush
-- BookCalls.saveAll [loaded changed]
-- flush
update book set name=? where id=?
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.saveAll [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.saveAll [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.saveAll [replaced, replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveAll [loaded replaced, loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveAndFlush [new]
insert into book (name) values (?)
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- flush
-- BookCalls.saveAndFlush [new empty]
insert into book (name) values (?)
-- flush
-- BookCalls.saveAndFlush [same, same empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
-- BookCalls.saveAndFlush [changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- flush
-- BookCalls.saveAndFlush [changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
update book set name=? where id=?
-- flush
-- BookCalls.saveAndFlush [loaded]
-- flush
-- BookCalls.saveAndFlush [loaded changed]
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- flush
-- BookCalls.saveAndFlush [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.saveAndFlush [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.saveAndFlush [replaced, replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
insert into book_writer (books_id,writers_id) values (?,?)
-- flush
-- BookCalls.saveAndFlush [loaded replaced, loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
insert into book_writer (books_id,writers_id) values (?,?)
-- flush
-- BookCalls.saveTwice [new]
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveTwice [new empty]
insert into book (name) values (?)
-- flush
-- BookCalls.saveTwice [same, same empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
-- BookCalls.saveTwice [changed]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.saveTwice [changed empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
-- flush
update book set name=? where id=?
-- BookCalls.saveTwice [loaded]
-- flush
-- BookCalls.saveTwice [loaded changed]
-- flush
update book set name=? where id=?
delete from book_writer where books_id=? and writers_id=?
-- BookCalls.saveTwice [gone]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BookCalls.saveTwice [unread]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
-- flush
-- BookCalls.saveTwice [replaced, replaced empty]
select b1_0.id,b1_0.name from book b1_0 where b1_0.id=?
select w1_0.books_id,w1_1.id,w1_1.name from book_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.books_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- BookCalls.saveTwice [loaded replaced, loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- FilmCalls.count [there, there empty, gone]
select count(*) from film f1_0
-- flush
-- FilmCalls.delete [new, new empty]
-- flush
-- FilmCalls.delete [same, changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.delete [same empty, changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
delete from film where id=?
-- FilmCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.delete [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.delete [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.delete [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.delete [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film where id=?
-- FilmCalls.delete [loaded replaced empty]
-- flush
delete from film where id=?
-- FilmCalls.deleteAll [there, there empty]
select f1_0.id,f1_0.name from film f1_0
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteAll [gone]
select f1_0.id,f1_0.name from film f1_0
-- flush
-- FilmCalls.deleteAllById [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteAllById [loaded]
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteAllById [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.id in (?,?))
delete from film f1_0 where f1_0.id in (?,?)
-- flush
-- FilmCalls.deleteAllInBatch [there, there empty, gone]
delete from film_writer to_delete_
delete from film f1_0
-- flush
-- FilmCalls.deleteById [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.deleteById [loaded]
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.deleteById [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.deleteByName [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.name=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.deleteByName [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.name=?
-- flush
-- FilmCalls.deleteThese [new, new empty]
-- flush
-- FilmCalls.deleteThese [same, changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [same empty, changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [loaded, loaded changed, loaded replaced]
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.deleteThese [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film_writer where film_id=?
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteThese [loaded replaced empty]
-- flush
delete from film where id=?
delete from film where id=?
-- FilmCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- FilmCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.id=? or f1_0.id=?)
delete from film f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- FilmCalls.deleteTheseInBatch [loaded changed]
update film set name=? where id=?
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.id=? or f1_0.id=?)
delete from film f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- FilmCalls.deleteTheseInBatch [loaded replaced]
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.id=? or f1_0.id=?)
delete from film f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- FilmCalls.deleteTheseInBatch [loaded replaced empty]
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.id=? or f1_0.id=?)
delete from film f1_0 where f1_0.id=? or f1_0.id=?
-- flush
-- FilmCalls.dropByName [there, there empty, gone]
delete from film_writer to_delete_ where to_delete_.film_id in (select f1_0.id from film f1_0 where f1_0.name=?)
delete from film f1_0 where f1_0.name=?
-- flush
-- FilmCalls.existsById [there, there empty, loaded, gone]
select count(*) from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.find [there, there empty, gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.find [loaded]
-- flush
-- FilmCalls.findAll [there, there empty, gone]
select f1_0.id,f1_0.name from film f1_0
-- flush
-- FilmCalls.findAllById [there, there empty, loaded, gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id in (?,?)
-- flush
-- FilmCalls.findAllSorted [there, there empty, gone]
select f1_0.id,f1_0.name from film f1_0 order by f1_0.name
-- flush
-- FilmCalls.findAndDelete [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.findAndDelete [loaded]
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.findAndDelete [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with NoSuchElementException
-- FilmCalls.findAndSave [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
update film set name=? where id=?
-- FilmCalls.findAndSave [loaded]
-- flush
update film set name=? where id=?
-- FilmCalls.findAndSave [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with NoSuchElementException
-- FilmCalls.findById [there, there empty, gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.findById [loaded]
-- flush
-- FilmCalls.findPage [there, there empty]
select f1_0.id,f1_0.name from film f1_0 offset ? rows fetch first ? rows only
select count(f1_0.id) from film f1_0
-- flush
-- FilmCalls.findPage [gone]
select f1_0.id,f1_0.name from film f1_0 offset ? rows fetch first ? rows only
-- flush
-- FilmCalls.findTwice [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.findTwice [loaded]
-- flush
-- FilmCalls.findTwice [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.getReference [there, there empty, loaded, gone]
-- flush
-- FilmCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- FilmCalls.merge [new]
insert into film (name) values (?)
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [new empty]
insert into film (name) values (?)
-- flush
-- FilmCalls.merge [same, same empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
-- FilmCalls.merge [changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
-- FilmCalls.merge [loaded]
-- flush
-- FilmCalls.merge [loaded changed]
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with OptimisticLockException
-- FilmCalls.merge [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.merge [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [loaded replaced]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.merge [loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.persist [new]
insert into film (name) values (?)
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.persist [new empty]
insert into film (name) values (?)
-- flush
-- FilmCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- FilmCalls.persist [loaded]
-- flush
-- FilmCalls.persist [loaded changed]
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.persist [loaded replaced]
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.persist [loaded replaced empty]
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.remove [new, new empty]
-- flush
-- FilmCalls.remove [same, changed, loaded, loaded changed, unread, replaced, loaded replaced]
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.remove [same empty, changed empty, replaced empty, loaded replaced empty]
-- flush
delete from film where id=?
-- FilmCalls.remove [gone]
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- fails with StaleObjectStateException
-- FilmCalls.removeByName [there, there empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.name=?
-- flush
delete from film_writer where film_id=?
delete from film where id=?
-- FilmCalls.removeByName [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.name=?
-- flush
-- FilmCalls.save [new]
insert into film (name) values (?)
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [new empty]
insert into film (name) values (?)
-- flush
-- FilmCalls.save [same, same empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
-- FilmCalls.save [changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
-- FilmCalls.save [loaded]
-- flush
-- FilmCalls.save [loaded changed]
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with OptimisticLockException
-- FilmCalls.save [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.save [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [loaded replaced]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.save [loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [new]
insert into film (name) values (?)
insert into film (name) values (?)
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [new empty]
insert into film (name) values (?)
insert into film (name) values (?)
-- flush
-- FilmCalls.saveAll [same, same empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
-- FilmCalls.saveAll [changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
update film set name=? where id=?
-- FilmCalls.saveAll [loaded]
-- flush
-- FilmCalls.saveAll [loaded changed]
-- flush
update film set name=? where id=?
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with OptimisticLockException
-- FilmCalls.saveAll [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.saveAll [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [loaded replaced]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAll [loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveAndFlush [new]
insert into film (name) values (?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [new empty]
insert into film (name) values (?)
-- flush
-- FilmCalls.saveAndFlush [same, same empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
-- FilmCalls.saveAndFlush [changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
update film set name=? where id=?
-- flush
-- FilmCalls.saveAndFlush [loaded]
-- flush
-- FilmCalls.saveAndFlush [loaded changed]
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with OptimisticLockException
-- FilmCalls.saveAndFlush [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.saveAndFlush [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [loaded replaced]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveAndFlush [loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- flush
-- FilmCalls.saveTwice [new]
insert into film (name) values (?)
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [new empty]
insert into film (name) values (?)
-- flush
-- FilmCalls.saveTwice [same, same empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
-- FilmCalls.saveTwice [changed]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [changed empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
-- flush
update film set name=? where id=?
-- FilmCalls.saveTwice [loaded]
-- flush
-- FilmCalls.saveTwice [loaded changed]
-- flush
update film set name=? where id=?
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [gone]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- fails with OptimisticLockException
-- FilmCalls.saveTwice [unread]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
-- flush
-- FilmCalls.saveTwice [replaced]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [replaced empty]
select f1_0.id,f1_0.name from film f1_0 where f1_0.id=?
select w1_0.film_id,w1_1.id,w1_1.name from film_writer w1_0 join writer w1_1 on w1_1.id=w1_0.writers_id where w1_0.film_id=?
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [loaded replaced]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
delete from film_writer where film_id=?
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
insert into film_writer (film_id,writers_id) values (?,?)
-- FilmCalls.saveTwice [loaded replaced empty]
select w1_0.id,w1_0.name from writer w1_0 where w1_0.id=?
-- flush
insert into film_writer (film_id,writers_id) values (?,?)
-- CartCalls.count [there, there empty, gone]
select count(*) from cart c1_0
-- flush
-- CartCalls.delete [new, new empty]
-- flush
-- CartCalls.delete [same]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.delete [same empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
-- CartCalls.delete [changed]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.delete [changed empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.delete [loaded, loaded changed]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.delete [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.delete [unread]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteAll [there]
select c1_0.id,c1_0.name from cart c1_0
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteAll [there empty]
select c1_0.id,c1_0.name from cart c1_0
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
delete from cart where id=?
-- CartCalls.deleteAll [gone]
select c1_0.id,c1_0.name from cart c1_0
-- flush
-- CartCalls.deleteAllById [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteAllById [there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
delete from cart where id=?
-- CartCalls.deleteAllById [loaded]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteAllById [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.deleteAllByIdInBatch [there, loaded]
delete from cart c1_0 where c1_0.id in (?,?)
-- fails with ConstraintViolationException
-- CartCalls.deleteAllByIdInBatch [there empty, gone]
delete from cart c1_0 where c1_0.id in (?,?)
-- flush
-- CartCalls.deleteAllInBatch [there]
delete from cart c1_0
-- fails with ConstraintViolationException
-- CartCalls.deleteAllInBatch [there empty, gone]
delete from cart c1_0
-- flush
-- CartCalls.deleteById [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteById [there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
-- CartCalls.deleteById [loaded]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteById [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.deleteByName [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteByName [there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
-- CartCalls.deleteByName [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
-- flush
-- CartCalls.deleteThese [new, new empty]
-- flush
-- CartCalls.deleteThese [same]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteThese [same empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
delete from cart where id=?
-- CartCalls.deleteThese [changed]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select ci1_0.id,ci1_0.amount,ci1_0.cart_id,o1_0.item_id,o1_0.id,o1_0.text from cart_item ci1_0 left join cart_option o1_0 on ci1_0.id=o1_0.item_id where ci1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteThese [changed empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteThese [loaded, loaded changed]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteThese [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.deleteThese [unread]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- CartCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from cart c1_0 where c1_0.id=? or c1_0.id=?
-- fails with ConstraintViolationException
-- CartCalls.deleteTheseInBatch [same empty, changed empty, gone]
delete from cart c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- CartCalls.deleteTheseInBatch [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart c1_0 where c1_0.id=? or c1_0.id=?
-- fails with ConstraintViolationException
-- CartCalls.dropByName [there]
delete from cart c1_0 where c1_0.name=?
-- fails with ConstraintViolationException
-- CartCalls.dropByName [there empty, gone]
delete from cart c1_0 where c1_0.name=?
-- flush
-- CartCalls.existsById [there, there empty, loaded, gone]
select count(*) from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.find [there, there empty, gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.find [loaded]
-- flush
-- CartCalls.findAll [there, there empty, gone]
select c1_0.id,c1_0.name from cart c1_0
-- flush
-- CartCalls.findAllById [there, there empty, loaded, gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id in (?,?)
-- flush
-- CartCalls.findAllSorted [there, there empty, gone]
select c1_0.id,c1_0.name from cart c1_0 order by c1_0.name
-- flush
-- CartCalls.findAndDelete [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.findAndDelete [there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
-- CartCalls.findAndDelete [loaded]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.findAndDelete [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CartCalls.findAndSave [there, there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
update cart set name=? where id=?
-- CartCalls.findAndSave [loaded]
-- flush
update cart set name=? where id=?
-- CartCalls.findAndSave [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- CartCalls.findById [there, there empty, gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.findById [loaded]
-- flush
-- CartCalls.findPage [there, there empty]
select c1_0.id,c1_0.name from cart c1_0 offset ? rows fetch first ? rows only
select count(c1_0.id) from cart c1_0
-- flush
-- CartCalls.findPage [gone]
select c1_0.id,c1_0.name from cart c1_0 offset ? rows fetch first ? rows only
-- flush
-- CartCalls.findTwice [there, there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.findTwice [loaded]
-- flush
-- CartCalls.findTwice [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- flush
-- CartCalls.getReference [there, there empty, loaded, gone]
-- flush
-- CartCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- CartCalls.merge [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.merge [new empty]
insert into cart (name) values (?)
-- flush
-- CartCalls.merge [same, unread]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
-- CartCalls.merge [same empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- flush
-- CartCalls.merge [changed]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.merge [changed empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
-- CartCalls.merge [loaded]
-- flush
-- CartCalls.merge [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.merge [gone]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CartCalls.persist [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.persist [new empty]
insert into cart (name) values (?)
-- flush
-- CartCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- CartCalls.persist [loaded]
-- flush
-- CartCalls.persist [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.remove [new, new empty]
-- flush
-- CartCalls.remove [same, changed, loaded, loaded changed]
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.remove [same empty, changed empty]
-- flush
delete from cart where id=?
-- CartCalls.remove [gone]
-- flush
delete from cart_option where id=?
-- fails with StaleObjectStateException
-- CartCalls.remove [unread]
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.removeByName [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- CartCalls.removeByName [there empty]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
delete from cart where id=?
-- CartCalls.removeByName [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.name=?
-- flush
-- CartCalls.save [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.save [new empty]
insert into cart (name) values (?)
-- flush
-- CartCalls.save [same, unread]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
-- CartCalls.save [same empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- flush
-- CartCalls.save [changed]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.save [changed empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
-- CartCalls.save [loaded]
-- flush
-- CartCalls.save [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.save [gone]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CartCalls.saveAll [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.saveAll [new empty]
insert into cart (name) values (?)
insert into cart (name) values (?)
-- flush
-- CartCalls.saveAll [same, unread]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
-- CartCalls.saveAll [same empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- flush
-- CartCalls.saveAll [changed]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.saveAll [changed empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart set name=? where id=?
-- CartCalls.saveAll [loaded]
-- flush
-- CartCalls.saveAll [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.saveAll [gone]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CartCalls.saveAndFlush [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.saveAndFlush [new empty]
insert into cart (name) values (?)
-- flush
-- CartCalls.saveAndFlush [same, unread]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
-- CartCalls.saveAndFlush [same empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- flush
-- CartCalls.saveAndFlush [changed]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- flush
-- CartCalls.saveAndFlush [changed empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
update cart set name=? where id=?
-- flush
-- CartCalls.saveAndFlush [loaded]
-- flush
-- CartCalls.saveAndFlush [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- flush
-- CartCalls.saveAndFlush [gone]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- CartCalls.saveTwice [new]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- CartCalls.saveTwice [new empty]
insert into cart (name) values (?)
-- flush
-- CartCalls.saveTwice [same, unread]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
-- CartCalls.saveTwice [same empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
-- flush
-- CartCalls.saveTwice [changed]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart_item set amount=?,cart_id=? where id=?
update cart set name=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.saveTwice [changed empty]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
-- CartCalls.saveTwice [loaded]
-- flush
-- CartCalls.saveTwice [loaded changed]
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
update cart set name=? where id=?
update cart_item set amount=?,cart_id=? where id=?
update cart_option set item_id=?,text=? where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- CartCalls.saveTwice [gone]
select c1_0.id,c1_0.name,i1_0.cart_id,i1_0.id,i1_0.amount from cart c1_0 left join cart_item i1_0 on c1_0.id=i1_0.cart_id where c1_0.id=?
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- OrderCalls.count [there, there empty, gone]
select count(*) from orders o1_0
-- flush
-- OrderCalls.delete [new, new empty]
-- flush
-- OrderCalls.delete [same]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.delete [same empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
-- OrderCalls.delete [changed]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
delete from order_line where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.delete [changed empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.delete [loaded, loaded changed]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.delete [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.delete [unread]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteAll [there]
select o1_0.id,o1_0.name from orders o1_0
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteAll [there empty]
select o1_0.id,o1_0.name from orders o1_0
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
delete from orders where id=?
-- OrderCalls.deleteAll [gone]
select o1_0.id,o1_0.name from orders o1_0
-- flush
-- OrderCalls.deleteAllById [there]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteAllById [there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
delete from orders where id=?
-- OrderCalls.deleteAllById [loaded]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteAllById [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.deleteAllByIdInBatch [there, loaded]
delete from orders o1_0 where o1_0.id in (?,?)
-- fails with ConstraintViolationException
-- OrderCalls.deleteAllByIdInBatch [there empty, gone]
delete from orders o1_0 where o1_0.id in (?,?)
-- flush
-- OrderCalls.deleteAllInBatch [there]
delete from orders o1_0
-- fails with ConstraintViolationException
-- OrderCalls.deleteAllInBatch [there empty, gone]
delete from orders o1_0
-- flush
-- OrderCalls.deleteById [there]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteById [there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
-- OrderCalls.deleteById [loaded]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteById [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.deleteByName [there]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteByName [there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
-- OrderCalls.deleteByName [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
-- flush
-- OrderCalls.deleteThese [new, new empty]
-- flush
-- OrderCalls.deleteThese [same]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteThese [same empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
delete from orders where id=?
-- OrderCalls.deleteThese [changed]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select ol1_0.id,ol1_0.amount,ol1_0.order_id from order_line ol1_0 where ol1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
delete from order_line where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteThese [changed empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteThese [loaded, loaded changed]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteThese [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.deleteThese [unread]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- OrderCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from orders o1_0 where o1_0.id=? or o1_0.id=?
-- fails with ConstraintViolationException
-- OrderCalls.deleteTheseInBatch [same empty, changed empty, gone]
delete from orders o1_0 where o1_0.id=? or o1_0.id=?
-- flush
-- OrderCalls.deleteTheseInBatch [loaded changed]
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
delete from orders o1_0 where o1_0.id=? or o1_0.id=?
-- fails with ConstraintViolationException
-- OrderCalls.dropByName [there]
delete from orders o1_0 where o1_0.name=?
-- fails with ConstraintViolationException
-- OrderCalls.dropByName [there empty, gone]
delete from orders o1_0 where o1_0.name=?
-- flush
-- OrderCalls.existsById [there, there empty, loaded, gone]
select count(*) from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.find [there, there empty, gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.find [loaded]
-- flush
-- OrderCalls.findAll [there, there empty, gone]
select o1_0.id,o1_0.name from orders o1_0
-- flush
-- OrderCalls.findAllById [there, there empty, loaded, gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id in (?,?)
-- flush
-- OrderCalls.findAllSorted [there, there empty, gone]
select o1_0.id,o1_0.name from orders o1_0 order by o1_0.name
-- flush
-- OrderCalls.findAndDelete [there]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.findAndDelete [there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
-- OrderCalls.findAndDelete [loaded]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.findAndDelete [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with NoSuchElementException
-- OrderCalls.findAndSave [there, there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
update orders set name=? where id=?
-- OrderCalls.findAndSave [loaded]
-- flush
update orders set name=? where id=?
-- OrderCalls.findAndSave [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with NoSuchElementException
-- OrderCalls.findById [there, there empty, gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.findById [loaded]
-- flush
-- OrderCalls.findPage [there, there empty]
select o1_0.id,o1_0.name from orders o1_0 offset ? rows fetch first ? rows only
select count(o1_0.id) from orders o1_0
-- flush
-- OrderCalls.findPage [gone]
select o1_0.id,o1_0.name from orders o1_0 offset ? rows fetch first ? rows only
-- flush
-- OrderCalls.findTwice [there, there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.findTwice [loaded]
-- flush
-- OrderCalls.findTwice [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- flush
-- OrderCalls.getReference [there, there empty, loaded, gone]
-- flush
-- OrderCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- OrderCalls.merge [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- OrderCalls.merge [new empty]
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
-- OrderCalls.merge [same, same empty, unread]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
-- OrderCalls.merge [changed]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.merge [changed empty]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
-- OrderCalls.merge [loaded]
-- flush
-- OrderCalls.merge [loaded changed]
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.merge [gone]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with OptimisticLockException
-- OrderCalls.persist [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- OrderCalls.persist [new empty]
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
-- OrderCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- OrderCalls.persist [loaded]
-- flush
-- OrderCalls.persist [loaded changed]
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.remove [new, new empty]
-- flush
-- OrderCalls.remove [same, changed, loaded, loaded changed]
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.remove [same empty, changed empty]
-- flush
delete from orders where id=?
-- OrderCalls.remove [gone]
-- flush
delete from order_line where id=?
-- fails with StaleObjectStateException
-- OrderCalls.remove [unread]
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.removeByName [there]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from order_line where id=?
delete from order_line where id=?
delete from orders where id=?
-- OrderCalls.removeByName [there empty]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
select l1_0.order_id,l1_0.id,l1_0.amount from order_line l1_0 where l1_0.order_id=?
-- flush
delete from orders where id=?
-- OrderCalls.removeByName [gone]
select o1_0.id,o1_0.name from orders o1_0 where o1_0.name=?
-- flush
-- OrderCalls.save [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- OrderCalls.save [new empty]
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
-- OrderCalls.save [same, same empty, unread]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
-- OrderCalls.save [changed]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.save [changed empty]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
-- OrderCalls.save [loaded]
-- flush
-- OrderCalls.save [loaded changed]
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.save [gone]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with OptimisticLockException
-- OrderCalls.saveAll [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- OrderCalls.saveAll [new empty]
select nextval('orders_seq')
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into orders (name,id) values (?,?)
-- OrderCalls.saveAll [same, same empty, unread]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
-- OrderCalls.saveAll [changed]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.saveAll [changed empty]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update orders set name=? where id=?
-- OrderCalls.saveAll [loaded]
-- flush
-- OrderCalls.saveAll [loaded changed]
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.saveAll [gone]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with OptimisticLockException
-- OrderCalls.saveAndFlush [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- flush
-- OrderCalls.saveAndFlush [new empty]
select nextval('orders_seq')
insert into orders (name,id) values (?,?)
-- flush
-- OrderCalls.saveAndFlush [same, same empty, unread]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
-- OrderCalls.saveAndFlush [changed]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
insert into order_line (amount,order_id,id) values (?,?,?)
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
-- flush
-- OrderCalls.saveAndFlush [changed empty]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
-- flush
-- OrderCalls.saveAndFlush [loaded]
-- flush
-- OrderCalls.saveAndFlush [loaded changed]
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- flush
-- OrderCalls.saveAndFlush [gone]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with OptimisticLockException
-- OrderCalls.saveTwice [new]
select nextval('orders_seq')
select nextval('order_line_seq')
select nextval('order_line_seq')
-- flush
insert into orders (name,id) values (?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
-- OrderCalls.saveTwice [new empty]
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
-- OrderCalls.saveTwice [same, same empty, unread]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
-- OrderCalls.saveTwice [changed]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update order_line set amount=?,order_id=? where id=?
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.saveTwice [changed empty]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
-- OrderCalls.saveTwice [loaded]
-- flush
-- OrderCalls.saveTwice [loaded changed]
-- flush
insert into order_line (amount,order_id,id) values (?,?,?)
update orders set name=? where id=?
update order_line set amount=?,order_id=? where id=?
update order_line set amount=?,order_id=? where id=?
-- OrderCalls.saveTwice [gone]
select o1_0.id,o1_0.name,l1_0.order_id,l1_0.id,l1_0.amount from orders o1_0 left join order_line l1_0 on o1_0.id=l1_0.order_id where o1_0.id=?
select o1_0.id,o1_0.name from orders o1_0 where o1_0.id=?
-- fails with OptimisticLockException
-- ShelfCalls.count [there, there empty, gone]
select count(*) from shelf s1_0
-- flush
-- ShelfCalls.delete [new, new empty]
-- flush
-- ShelfCalls.delete [same, changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- fails with TransientObjectException
-- ShelfCalls.delete [same empty, changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- ShelfCalls.delete [loaded, loaded changed]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.delete [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.delete [unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteAll [there]
select s1_0.id,s1_0.name from shelf s1_0
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteAll [there empty]
select s1_0.id,s1_0.name from shelf s1_0
-- flush
delete from shelf where id=?
delete from shelf where id=?
-- ShelfCalls.deleteAll [gone]
select s1_0.id,s1_0.name from shelf s1_0
-- flush
-- ShelfCalls.deleteAllById [there]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteAllById [there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
delete from shelf where id=?
-- ShelfCalls.deleteAllById [loaded]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.deleteAllById [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.deleteAllByIdInBatch [there, loaded]
delete from shelf s1_0 where s1_0.id in (?,?)
-- fails with ConstraintViolationException
-- ShelfCalls.deleteAllByIdInBatch [there empty, gone]
delete from shelf s1_0 where s1_0.id in (?,?)
-- flush
-- ShelfCalls.deleteAllInBatch [there]
delete from shelf s1_0
-- fails with ConstraintViolationException
-- ShelfCalls.deleteAllInBatch [there empty, gone]
delete from shelf s1_0
-- flush
-- ShelfCalls.deleteById [there]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteById [there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- ShelfCalls.deleteById [loaded]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.deleteById [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.deleteByName [there]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteByName [there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
delete from shelf where id=?
-- ShelfCalls.deleteByName [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
-- ShelfCalls.deleteThese [new, new empty]
-- flush
-- ShelfCalls.deleteThese [same, changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- fails with TransientObjectException
-- ShelfCalls.deleteThese [same empty, changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
delete from shelf where id=?
-- ShelfCalls.deleteThese [loaded, loaded changed]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.deleteThese [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.deleteThese [unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ShelfCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from shelf s1_0 where s1_0.id=? or s1_0.id=?
-- fails with ConstraintViolationException
-- ShelfCalls.deleteTheseInBatch [same empty, changed empty, gone]
delete from shelf s1_0 where s1_0.id=? or s1_0.id=?
-- flush
-- ShelfCalls.deleteTheseInBatch [loaded changed]
update shelf set name=? where id=?
update shelf set name=? where id=?
delete from shelf s1_0 where s1_0.id=? or s1_0.id=?
-- fails with ConstraintViolationException
-- ShelfCalls.dropByName [there]
delete from shelf s1_0 where s1_0.name=?
-- fails with ConstraintViolationException
-- ShelfCalls.dropByName [there empty, gone]
delete from shelf s1_0 where s1_0.name=?
-- flush
-- ShelfCalls.existsById [there, there empty, loaded, gone]
select count(*) from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.find [there, there empty, gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.find [loaded]
-- flush
-- ShelfCalls.findAll [there, there empty, gone]
select s1_0.id,s1_0.name from shelf s1_0
-- flush
-- ShelfCalls.findAllById [there, there empty, loaded, gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id in (?,?)
-- flush
-- ShelfCalls.findAllSorted [there, there empty, gone]
select s1_0.id,s1_0.name from shelf s1_0 order by s1_0.name
-- flush
-- ShelfCalls.findAndDelete [there]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.findAndDelete [there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
delete from shelf where id=?
-- ShelfCalls.findAndDelete [loaded]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.findAndDelete [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- ShelfCalls.findAndSave [there, there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.findAndSave [loaded]
-- flush
update shelf set name=? where id=?
-- ShelfCalls.findAndSave [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with NoSuchElementException
-- ShelfCalls.findById [there, there empty, gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.findById [loaded]
-- flush
-- ShelfCalls.findPage [there, there empty]
select s1_0.id,s1_0.name from shelf s1_0 offset ? rows fetch first ? rows only
select count(s1_0.id) from shelf s1_0
-- flush
-- ShelfCalls.findPage [gone]
select s1_0.id,s1_0.name from shelf s1_0 offset ? rows fetch first ? rows only
-- flush
-- ShelfCalls.findTwice [there, there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.findTwice [loaded]
-- flush
-- ShelfCalls.findTwice [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ShelfCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ShelfCalls.merge [new, new empty]
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.merge [same]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- ShelfCalls.merge [same empty, unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.merge [changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.merge [changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.merge [loaded]
-- flush
-- ShelfCalls.merge [loaded changed]
-- flush
update shelf set name=? where id=?
-- ShelfCalls.merge [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShelfCalls.persist [new, new empty]
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- ShelfCalls.persist [loaded]
-- flush
-- ShelfCalls.persist [loaded changed]
-- flush
update shelf set name=? where id=?
-- ShelfCalls.remove [new, new empty]
-- flush
-- ShelfCalls.remove [same, changed, unread]
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.remove [same empty, changed empty]
-- flush
delete from shelf where id=?
-- ShelfCalls.remove [loaded, loaded changed]
-- flush
-- fails with TransientObjectException
-- ShelfCalls.remove [gone]
-- flush
delete from shelf where id=?
-- fails with StaleObjectStateException
-- ShelfCalls.removeByName [there]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
delete from shelf where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- ShelfCalls.removeByName [there empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
delete from shelf where id=?
-- ShelfCalls.removeByName [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.name=?
-- flush
-- ShelfCalls.save [new, new empty]
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.save [same]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- ShelfCalls.save [same empty, unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.save [changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.save [changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.save [loaded]
-- flush
-- ShelfCalls.save [loaded changed]
-- flush
update shelf set name=? where id=?
-- ShelfCalls.save [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShelfCalls.saveAll [new, new empty]
insert into shelf (name) values (?)
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.saveAll [same]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- ShelfCalls.saveAll [same empty, unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.saveAll [changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
update shelf set name=? where id=?
update shelf set name=? where id=?
-- ShelfCalls.saveAll [changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
update shelf set name=? where id=?
update shelf set name=? where id=?
-- ShelfCalls.saveAll [loaded]
-- flush
-- ShelfCalls.saveAll [loaded changed]
-- flush
update shelf set name=? where id=?
update shelf set name=? where id=?
-- ShelfCalls.saveAll [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShelfCalls.saveAndFlush [new, new empty]
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.saveAndFlush [same]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- ShelfCalls.saveAndFlush [same empty, unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.saveAndFlush [changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
update shelf set name=? where id=?
-- flush
-- ShelfCalls.saveAndFlush [changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
update shelf set name=? where id=?
-- flush
-- ShelfCalls.saveAndFlush [loaded]
-- flush
-- ShelfCalls.saveAndFlush [loaded changed]
update shelf set name=? where id=?
-- flush
-- ShelfCalls.saveAndFlush [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- ShelfCalls.saveTwice [new, new empty]
insert into shelf (name) values (?)
-- flush
-- ShelfCalls.saveTwice [same]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
-- ShelfCalls.saveTwice [same empty, unread]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
-- ShelfCalls.saveTwice [changed]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select si1_0.id,si1_0.shelf_id from shelf_item si1_0 where si1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.saveTwice [changed empty]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- flush
update shelf set name=? where id=?
-- ShelfCalls.saveTwice [loaded]
-- flush
-- ShelfCalls.saveTwice [loaded changed]
-- flush
update shelf set name=? where id=?
-- ShelfCalls.saveTwice [gone]
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
select s1_0.id,s1_0.name from shelf s1_0 where s1_0.id=?
-- fails with OptimisticLockException
-- BoxCalls.count [there, there empty, gone]
select count(*) from box b1_0
-- flush
-- BoxCalls.delete [new, new empty]
-- flush
-- BoxCalls.delete [same]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.delete [same empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
-- BoxCalls.delete [changed]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.delete [changed empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.delete [loaded, loaded changed]
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.delete [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.delete [unread]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteAll [there]
select b1_0.id,b1_0.name from box b1_0
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteAll [there empty]
select b1_0.id,b1_0.name from box b1_0
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
delete from box where id=?
-- BoxCalls.deleteAll [gone]
select b1_0.id,b1_0.name from box b1_0
-- flush
-- BoxCalls.deleteAllById [there]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteAllById [there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
delete from box where id=?
-- BoxCalls.deleteAllById [loaded]
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteAllById [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.deleteAllByIdInBatch [there, loaded]
delete from box b1_0 where b1_0.id in (?,?)
-- fails with ConstraintViolationException
-- BoxCalls.deleteAllByIdInBatch [there empty, gone]
delete from box b1_0 where b1_0.id in (?,?)
-- flush
-- BoxCalls.deleteAllInBatch [there]
delete from box b1_0
-- fails with ConstraintViolationException
-- BoxCalls.deleteAllInBatch [there empty, gone]
delete from box b1_0
-- flush
-- BoxCalls.deleteById [there]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteById [there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
-- BoxCalls.deleteById [loaded]
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteById [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.deleteByName [there]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteByName [there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
-- BoxCalls.deleteByName [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
-- flush
-- BoxCalls.deleteThese [new, new empty]
-- flush
-- BoxCalls.deleteThese [same]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteThese [same empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
delete from box where id=?
-- BoxCalls.deleteThese [changed]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select bp1_0.id,bp1_0.name from box_part bp1_0 where bp1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteThese [changed empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
insert into box_part (name) values (?)
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteThese [loaded, loaded changed]
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteThese [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.deleteThese [unread]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- BoxCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from box b1_0 where b1_0.id=? or b1_0.id=?
-- fails with ConstraintViolationException
-- BoxCalls.deleteTheseInBatch [same empty, changed empty, gone]
delete from box b1_0 where b1_0.id=? or b1_0.id=?
-- flush
-- BoxCalls.deleteTheseInBatch [loaded changed]
insert into box_part (name) values (?)
insert into box_part (name) values (?)
update box set name=? where id=?
update box_part set name=? where id=?
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box b1_0 where b1_0.id=? or b1_0.id=?
-- fails with ConstraintViolationException
-- BoxCalls.dropByName [there]
delete from box b1_0 where b1_0.name=?
-- fails with ConstraintViolationException
-- BoxCalls.dropByName [there empty, gone]
delete from box b1_0 where b1_0.name=?
-- flush
-- BoxCalls.existsById [there, there empty, loaded, gone]
select count(*) from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.find [there, there empty, gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.find [loaded]
-- flush
-- BoxCalls.findAll [there, there empty, gone]
select b1_0.id,b1_0.name from box b1_0
-- flush
-- BoxCalls.findAllById [there, there empty, loaded, gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id in (?,?)
-- flush
-- BoxCalls.findAllSorted [there, there empty, gone]
select b1_0.id,b1_0.name from box b1_0 order by b1_0.name
-- flush
-- BoxCalls.findAndDelete [there]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.findAndDelete [there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
-- BoxCalls.findAndDelete [loaded]
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.findAndDelete [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with NoSuchElementException
-- BoxCalls.findAndSave [there, there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
update box set name=? where id=?
-- BoxCalls.findAndSave [loaded]
-- flush
update box set name=? where id=?
-- BoxCalls.findAndSave [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with NoSuchElementException
-- BoxCalls.findById [there, there empty, gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.findById [loaded]
-- flush
-- BoxCalls.findPage [there, there empty]
select b1_0.id,b1_0.name from box b1_0 offset ? rows fetch first ? rows only
select count(b1_0.id) from box b1_0
-- flush
-- BoxCalls.findPage [gone]
select b1_0.id,b1_0.name from box b1_0 offset ? rows fetch first ? rows only
-- flush
-- BoxCalls.findTwice [there, there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.findTwice [loaded]
-- flush
-- BoxCalls.findTwice [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- flush
-- BoxCalls.getReference [there, there empty, loaded, gone]
-- flush
-- BoxCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- BoxCalls.merge [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.merge [new empty]
insert into box (name) values (?)
-- flush
-- BoxCalls.merge [same, same empty, unread]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
-- flush
-- BoxCalls.merge [changed]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.merge [changed empty]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.merge [loaded]
-- flush
-- BoxCalls.merge [loaded changed]
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.merge [gone]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BoxCalls.persist [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.persist [new empty]
insert into box (name) values (?)
-- flush
-- BoxCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- BoxCalls.persist [loaded]
-- flush
-- BoxCalls.persist [loaded changed]
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.remove [new, new empty]
-- flush
-- BoxCalls.remove [same, changed, loaded, loaded changed]
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.remove [same empty, changed empty]
-- flush
delete from box where id=?
-- BoxCalls.remove [gone]
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
-- fails with StaleObjectStateException
-- BoxCalls.remove [unread]
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.removeByName [there]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
update box_part set box_id=null where box_id=?
delete from box_part where id=?
delete from box_part where id=?
delete from box where id=?
-- BoxCalls.removeByName [there empty]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
select p1_0.box_id,p1_0.id,p1_0.name from box_part p1_0 where p1_0.box_id=?
-- flush
delete from box where id=?
-- BoxCalls.removeByName [gone]
select b1_0.id,b1_0.name from box b1_0 where b1_0.name=?
-- flush
-- BoxCalls.save [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.save [new empty]
insert into box (name) values (?)
-- flush
-- BoxCalls.save [same, same empty, unread]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
-- flush
-- BoxCalls.save [changed]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.save [changed empty]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.save [loaded]
-- flush
-- BoxCalls.save [loaded changed]
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.save [gone]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BoxCalls.saveAll [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.saveAll [new empty]
insert into box (name) values (?)
insert into box (name) values (?)
-- flush
-- BoxCalls.saveAll [same, same empty, unread]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
-- flush
-- BoxCalls.saveAll [changed]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
delete from box_part where id=?
-- BoxCalls.saveAll [changed empty]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box set name=? where id=?
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.saveAll [loaded]
-- flush
-- BoxCalls.saveAll [loaded changed]
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
delete from box_part where id=?
-- BoxCalls.saveAll [gone]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BoxCalls.saveAndFlush [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- flush
-- BoxCalls.saveAndFlush [new empty]
insert into box (name) values (?)
-- flush
-- BoxCalls.saveAndFlush [same, same empty, unread]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
-- flush
-- BoxCalls.saveAndFlush [changed]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- flush
-- BoxCalls.saveAndFlush [changed empty]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
update box set name=? where id=?
update box_part set box_id=? where id=?
-- flush
-- BoxCalls.saveAndFlush [loaded]
-- flush
-- BoxCalls.saveAndFlush [loaded changed]
insert into box_part (name) values (?)
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- flush
-- BoxCalls.saveAndFlush [gone]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- BoxCalls.saveTwice [new]
insert into box (name) values (?)
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box_part set box_id=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.saveTwice [new empty]
insert into box (name) values (?)
-- flush
-- BoxCalls.saveTwice [same, same empty, unread]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
-- flush
-- BoxCalls.saveTwice [changed]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.saveTwice [changed empty]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
insert into box_part (name) values (?)
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set box_id=? where id=?
-- BoxCalls.saveTwice [loaded]
-- flush
-- BoxCalls.saveTwice [loaded changed]
insert into box_part (name) values (?)
-- flush
update box set name=? where id=?
update box_part set name=? where id=?
update box_part set box_id=null where box_id=? and id=?
update box_part set box_id=? where id=?
delete from box_part where id=?
-- BoxCalls.saveTwice [gone]
select b1_0.id,b1_0.name,p1_0.box_id,p1_0.id,p1_0.name from box b1_0 left join box_part p1_0 on b1_0.id=p1_0.box_id where b1_0.id=?
select b1_0.id,b1_0.name from box b1_0 where b1_0.id=?
-- fails with OptimisticLockException
-- RackCalls.count [there, there empty, gone]
select count(*) from rack r1_0
-- flush
-- RackCalls.delete [new, new empty]
-- flush
-- RackCalls.delete [same]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.delete [same empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
-- RackCalls.delete [changed]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.delete [changed empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.delete [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.delete [loaded changed]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.delete [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.delete [unread]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteAll [there]
select r1_0.id,r1_0.name from rack r1_0
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteAll [there empty]
select r1_0.id,r1_0.name from rack r1_0
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
delete from rack where id=?
-- RackCalls.deleteAll [gone]
select r1_0.id,r1_0.name from rack r1_0
-- flush
-- RackCalls.deleteAllById [there]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteAllById [there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
delete from rack where id=?
-- RackCalls.deleteAllById [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteAllById [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.deleteAllByIdInBatch [there, loaded]
delete from rack r1_0 where r1_0.id in (?,?)
-- fails with ConstraintViolationException
-- RackCalls.deleteAllByIdInBatch [there empty, gone]
delete from rack r1_0 where r1_0.id in (?,?)
-- flush
-- RackCalls.deleteAllInBatch [there]
delete from rack r1_0
-- fails with ConstraintViolationException
-- RackCalls.deleteAllInBatch [there empty, gone]
delete from rack r1_0
-- flush
-- RackCalls.deleteById [there]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteById [there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
-- RackCalls.deleteById [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteById [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.deleteByName [there]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteByName [there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
-- RackCalls.deleteByName [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
-- flush
-- RackCalls.deleteThese [new, new empty]
-- flush
-- RackCalls.deleteThese [same]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteThese [same empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
delete from rack where id=?
-- RackCalls.deleteThese [changed]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteThese [changed empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteThese [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteThese [loaded changed]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteThese [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.deleteThese [unread]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- RackCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from rack r1_0 where r1_0.id=? or r1_0.id=?
-- fails with ConstraintViolationException
-- RackCalls.deleteTheseInBatch [same empty, changed empty, gone]
delete from rack r1_0 where r1_0.id=? or r1_0.id=?
-- flush
-- RackCalls.deleteTheseInBatch [loaded changed]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack r1_0 where r1_0.id=? or r1_0.id=?
-- fails with ConstraintViolationException
-- RackCalls.dropByName [there]
delete from rack r1_0 where r1_0.name=?
-- fails with ConstraintViolationException
-- RackCalls.dropByName [there empty, gone]
delete from rack r1_0 where r1_0.name=?
-- flush
-- RackCalls.existsById [there, there empty, loaded, gone]
select count(*) from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.find [there, there empty, gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.find [loaded]
-- flush
-- RackCalls.findAll [there, there empty, gone]
select r1_0.id,r1_0.name from rack r1_0
-- flush
-- RackCalls.findAllById [there, there empty, loaded, gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id in (?,?)
-- flush
-- RackCalls.findAllSorted [there, there empty, gone]
select r1_0.id,r1_0.name from rack r1_0 order by r1_0.name
-- flush
-- RackCalls.findAndDelete [there]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.findAndDelete [there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
-- RackCalls.findAndDelete [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.findAndDelete [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with NoSuchElementException
-- RackCalls.findAndSave [there, there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
update rack set name=? where id=?
-- RackCalls.findAndSave [loaded]
-- flush
update rack set name=? where id=?
-- RackCalls.findAndSave [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with NoSuchElementException
-- RackCalls.findById [there, there empty, gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.findById [loaded]
-- flush
-- RackCalls.findPage [there, there empty]
select r1_0.id,r1_0.name from rack r1_0 offset ? rows fetch first ? rows only
select count(r1_0.id) from rack r1_0
-- flush
-- RackCalls.findPage [gone]
select r1_0.id,r1_0.name from rack r1_0 offset ? rows fetch first ? rows only
-- flush
-- RackCalls.findTwice [there, there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.findTwice [loaded]
-- flush
-- RackCalls.findTwice [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- flush
-- RackCalls.getReference [there, there empty, loaded, gone]
-- flush
-- RackCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- RackCalls.merge [new]
insert into rack (name) values (?)
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.merge [new empty]
insert into rack (name) values (?)
-- flush
-- RackCalls.merge [same, same empty, unread]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
-- flush
-- RackCalls.merge [changed]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.merge [changed empty]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.merge [loaded]
-- flush
-- RackCalls.merge [loaded changed]
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.merge [gone]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RackCalls.persist [new]
insert into rack (name) values (?)
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.persist [new empty]
insert into rack (name) values (?)
-- flush
-- RackCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- RackCalls.persist [loaded]
-- flush
-- RackCalls.persist [loaded changed]
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.remove [new]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
-- RackCalls.remove [new empty]
-- flush
-- RackCalls.remove [same]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.remove [same empty]
-- flush
delete from rack where id=?
-- RackCalls.remove [changed]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.remove [changed empty]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
delete from rack where id=?
-- RackCalls.remove [loaded]
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.remove [loaded changed]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.remove [gone]
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
select null,rs1_0.name from rack_slot rs1_0 where rs1_0.code=? and rs1_0.line=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack where id=?
-- fails with StaleObjectStateException
-- RackCalls.remove [unread]
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.removeByName [there]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
update rack_slot set rack_id=null where rack_id=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack where id=?
-- RackCalls.removeByName [there empty]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
select s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack_slot s1_0 where s1_0.rack_id=?
-- flush
delete from rack where id=?
-- RackCalls.removeByName [gone]
select r1_0.id,r1_0.name from rack r1_0 where r1_0.name=?
-- flush
-- RackCalls.save [new]
insert into rack (name) values (?)
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.save [new empty]
insert into rack (name) values (?)
-- flush
-- RackCalls.save [same, same empty, unread]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
-- flush
-- RackCalls.save [changed]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.save [changed empty]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.save [loaded]
-- flush
-- RackCalls.save [loaded changed]
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.save [gone]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RackCalls.saveAll [new]
insert into rack (name) values (?)
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack (name) values (?)
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.saveAll [new empty]
insert into rack (name) values (?)
insert into rack (name) values (?)
-- flush
-- RackCalls.saveAll [same, same empty, unread]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
-- flush
-- RackCalls.saveAll [changed]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.saveAll [changed empty]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack set name=? where id=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.saveAll [loaded]
-- flush
-- RackCalls.saveAll [loaded changed]
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.saveAll [gone]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RackCalls.saveAndFlush [new]
insert into rack (name) values (?)
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- flush
-- RackCalls.saveAndFlush [new empty]
insert into rack (name) values (?)
-- flush
-- RackCalls.saveAndFlush [same, same empty, unread]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
-- flush
-- RackCalls.saveAndFlush [changed]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- flush
-- RackCalls.saveAndFlush [changed empty]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set rack_id=? where code=? and line=?
-- flush
-- RackCalls.saveAndFlush [loaded]
-- flush
-- RackCalls.saveAndFlush [loaded changed]
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- flush
-- RackCalls.saveAndFlush [gone]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- RackCalls.saveTwice [new]
insert into rack (name) values (?)
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
insert into rack_slot (name,code,line) values (?,?,?)
update rack_slot set rack_id=? where code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.saveTwice [new empty]
insert into rack (name) values (?)
-- flush
-- RackCalls.saveTwice [same, same empty, unread]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
-- flush
-- RackCalls.saveTwice [changed]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.saveTwice [changed empty]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set rack_id=? where code=? and line=?
-- RackCalls.saveTwice [loaded]
-- flush
-- RackCalls.saveTwice [loaded changed]
select rs1_0.code,rs1_0.line,rs1_0.name from rack_slot rs1_0 where (rs1_0.code,rs1_0.line) in ((?,?))
-- flush
insert into rack_slot (name,code,line) values (?,?,?)
update rack set name=? where id=?
update rack_slot set name=? where code=? and line=?
update rack_slot set rack_id=null where rack_id=? and code=? and line=?
update rack_slot set rack_id=? where code=? and line=?
delete from rack_slot where code=? and line=?
-- RackCalls.saveTwice [gone]
select r1_0.id,r1_0.name,s1_0.rack_id,s1_0.code,s1_0.line,s1_0.name from rack r1_0 left join rack_slot s1_0 on r1_0.id=s1_0.rack_id where r1_0.id=?
select r1_0.id,r1_0.name from rack r1_0 where r1_0.id=?
-- fails with OptimisticLockException
-- LedgeCalls.count [there, there empty, gone]
select count(*) from ledge l1_0
-- flush
-- LedgeCalls.delete [new, new empty, gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.delete [same]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.delete [same empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.delete [changed]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.delete [changed empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
delete from ledge_slot where code=? and ledge_id=?
delete from ledge where id=?
-- LedgeCalls.delete [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.delete [loaded changed]
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.delete [unread]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteAll [there]
select l1_0.id,l1_0.name from ledge l1_0
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteAll [there empty]
select l1_0.id,l1_0.name from ledge l1_0
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
delete from ledge where id=?
-- LedgeCalls.deleteAll [gone]
select l1_0.id,l1_0.name from ledge l1_0
-- flush
-- LedgeCalls.deleteAllById [there]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteAllById [there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
delete from ledge where id=?
-- LedgeCalls.deleteAllById [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteAllById [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.deleteAllByIdInBatch [there, loaded]
delete from ledge l1_0 where l1_0.id in (?,?)
-- fails with ConstraintViolationException
-- LedgeCalls.deleteAllByIdInBatch [there empty, gone]
delete from ledge l1_0 where l1_0.id in (?,?)
-- flush
-- LedgeCalls.deleteAllInBatch [there]
delete from ledge l1_0
-- fails with ConstraintViolationException
-- LedgeCalls.deleteAllInBatch [there empty, gone]
delete from ledge l1_0
-- flush
-- LedgeCalls.deleteById [there]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteById [there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.deleteById [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteById [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.deleteByName [there]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteByName [there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.deleteByName [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
-- flush
-- LedgeCalls.deleteThese [new, new empty, gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.deleteThese [same]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteThese [same empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
delete from ledge where id=?
-- LedgeCalls.deleteThese [changed]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteThese [changed empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
delete from ledge_slot where code=? and ledge_id=?
delete from ledge where id=?
delete from ledge_slot where code=? and ledge_id=?
delete from ledge where id=?
-- LedgeCalls.deleteThese [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteThese [loaded changed]
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteThese [unread]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.deleteTheseInBatch [new, new empty, same empty, changed empty, gone]
delete from ledge l1_0 where l1_0.id=? or l1_0.id=?
-- flush
-- LedgeCalls.deleteTheseInBatch [same, changed, loaded, unread]
delete from ledge l1_0 where l1_0.id=? or l1_0.id=?
-- fails with ConstraintViolationException
-- LedgeCalls.deleteTheseInBatch [loaded changed]
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with DataException
-- LedgeCalls.dropByName [there]
delete from ledge l1_0 where l1_0.name=?
-- fails with ConstraintViolationException
-- LedgeCalls.dropByName [there empty, gone]
delete from ledge l1_0 where l1_0.name=?
-- flush
-- LedgeCalls.existsById [there, there empty, loaded, gone]
select count(*) from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.find [there, there empty, gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.find [loaded]
-- flush
-- LedgeCalls.findAll [there, there empty, gone]
select l1_0.id,l1_0.name from ledge l1_0
-- flush
-- LedgeCalls.findAllById [there, there empty, loaded, gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id in (?,?)
-- flush
-- LedgeCalls.findAllSorted [there, there empty, gone]
select l1_0.id,l1_0.name from ledge l1_0 order by l1_0.name
-- flush
-- LedgeCalls.findAndDelete [there]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.findAndDelete [there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.findAndDelete [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.findAndDelete [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LedgeCalls.findAndSave [there, there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
update ledge set name=? where id=?
-- LedgeCalls.findAndSave [loaded]
-- flush
update ledge set name=? where id=?
-- LedgeCalls.findAndSave [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LedgeCalls.findById [there, there empty, gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.findById [loaded]
-- flush
-- LedgeCalls.findPage [there, there empty]
select l1_0.id,l1_0.name from ledge l1_0 offset ? rows fetch first ? rows only
select count(l1_0.id) from ledge l1_0
-- flush
-- LedgeCalls.findPage [gone]
select l1_0.id,l1_0.name from ledge l1_0 offset ? rows fetch first ? rows only
-- flush
-- LedgeCalls.findTwice [there, there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.findTwice [loaded]
-- flush
-- LedgeCalls.findTwice [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.getReference [there, there empty, loaded, gone]
-- flush
-- LedgeCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- LedgeCalls.merge [new, gone]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.merge [new empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
insert into ledge (name,id) values (?,?)
-- LedgeCalls.merge [same, same empty, unread]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
-- LedgeCalls.merge [changed]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.merge [changed empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.merge [loaded]
-- flush
-- LedgeCalls.merge [loaded changed]
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.persist [new]
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.persist [new empty]
-- flush
insert into ledge (name,id) values (?,?)
-- LedgeCalls.persist [same, same empty, changed empty, unread]
-- flush
insert into ledge (name,id) values (?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.persist [changed]
-- flush
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
insert into ledge (name,id) values (?,?)
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.persist [loaded]
-- flush
-- LedgeCalls.persist [loaded changed]
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.persist [gone]
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
-- LedgeCalls.remove [new, gone]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
-- LedgeCalls.remove [new empty]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
-- LedgeCalls.remove [same]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.remove [same empty]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.remove [changed]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.remove [changed empty]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.remove [loaded]
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.remove [loaded changed]
select null,ls1_0.name from ledge_slot ls1_0 where ls1_0.code=? and ls1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.remove [unread]
select null,l1_0.name from ledge l1_0 where l1_0.id=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.removeByName [there]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
update ledge_slot set ledge_id=null where ledge_id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- LedgeCalls.removeByName [there empty]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
select s1_0.ledge_id,s1_0.code,s1_0.name from ledge_slot s1_0 where s1_0.ledge_id=?
-- flush
delete from ledge where id=?
-- LedgeCalls.removeByName [gone]
select l1_0.id,l1_0.name from ledge l1_0 where l1_0.name=?
-- flush
-- LedgeCalls.save [new, gone]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.save [new empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
insert into ledge (name,id) values (?,?)
-- LedgeCalls.save [same, same empty, unread]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
-- LedgeCalls.save [changed]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.save [changed empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.save [loaded]
-- flush
-- LedgeCalls.save [loaded changed]
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.saveAll [new, gone]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.saveAll [new empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge (name,id) values (?,?)
-- LedgeCalls.saveAll [same, same empty, unread]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
-- LedgeCalls.saveAll [changed]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.saveAll [changed empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge set name=? where id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.saveAll [loaded]
-- flush
-- LedgeCalls.saveAll [loaded changed]
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.saveAndFlush [new, gone]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- flush
-- LedgeCalls.saveAndFlush [new empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
insert into ledge (name,id) values (?,?)
-- flush
-- LedgeCalls.saveAndFlush [same, same empty, unread]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
-- LedgeCalls.saveAndFlush [changed]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with DataException
-- LedgeCalls.saveAndFlush [changed empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- flush
-- LedgeCalls.saveAndFlush [loaded]
-- flush
-- LedgeCalls.saveAndFlush [loaded changed]
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with DataException
-- LedgeCalls.saveTwice [new, gone]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge (name,id) values (?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge_slot set ledge_id=? where code=? and ledge_id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.saveTwice [new empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
insert into ledge (name,id) values (?,?)
-- LedgeCalls.saveTwice [same, same empty, unread]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
-- flush
-- LedgeCalls.saveTwice [changed]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- LedgeCalls.saveTwice [changed empty]
select l1_0.id,l1_0.name,s1_0.ledge_id,s1_0.code,s1_0.name from ledge l1_0 left join ledge_slot s1_0 on l1_0.id=s1_0.ledge_id where l1_0.id=?
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set ledge_id=? where code=? and ledge_id=?
-- LedgeCalls.saveTwice [loaded]
-- flush
-- LedgeCalls.saveTwice [loaded changed]
select ls1_0.code,ls1_0.ledge_id,ls1_0.name from ledge_slot ls1_0 where (ls1_0.code,ls1_0.ledge_id) in ((?,?))
-- flush
insert into ledge_slot (name,code,ledge_id) values (?,?,?)
update ledge set name=? where id=?
update ledge_slot set name=? where code=? and ledge_id=?
update ledge_slot set ledge_id=null where ledge_id=? and code=? and ledge_id=?
-- fails with JdbcSQLDataException
-- ChestCalls.count [there, there empty, gone]
select count(*) from chest c1_0
-- flush
-- ChestCalls.delete [new, new empty]
-- flush
-- ChestCalls.delete [same]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.delete [same empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
-- ChestCalls.delete [changed]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.delete [changed empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.delete [loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.delete [loaded changed]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.delete [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.delete [unread]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteAll [there]
select c1_0.id,c1_0.name from chest c1_0
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteAll [there empty]
select c1_0.id,c1_0.name from chest c1_0
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
delete from chest where id=?
-- ChestCalls.deleteAll [gone]
select c1_0.id,c1_0.name from chest c1_0
-- flush
-- ChestCalls.deleteAllById [there]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteAllById [there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
delete from chest where id=?
-- ChestCalls.deleteAllById [loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteAllById [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from chest_chest_part to_delete_ where to_delete_.chest_id in (select c1_0.id from chest c1_0 where c1_0.id in (?,?))
delete from chest c1_0 where c1_0.id in (?,?)
-- flush
-- ChestCalls.deleteAllInBatch [there, there empty, gone]
delete from chest_chest_part to_delete_
delete from chest c1_0
-- flush
-- ChestCalls.deleteById [there]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteById [there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
-- ChestCalls.deleteById [loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteById [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.deleteByName [there]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteByName [there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
-- ChestCalls.deleteByName [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
-- flush
-- ChestCalls.deleteThese [new, new empty]
-- flush
-- ChestCalls.deleteThese [same]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [same empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [changed]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select cp1_0.id,cp1_0.name from chest_part cp1_0 where cp1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [changed empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
insert into chest_part (name) values (?)
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [loaded changed]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteThese [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.deleteThese [unread]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ChestCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from chest_chest_part to_delete_ where to_delete_.chest_id in (select c1_0.id from chest c1_0 where c1_0.id=? or c1_0.id=?)
delete from chest c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- ChestCalls.deleteTheseInBatch [loaded changed]
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
update chest set name=? where id=?
update chest_part set name=? where id=?
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
delete from chest_chest_part to_delete_ where to_delete_.chest_id in (select c1_0.id from chest c1_0 where c1_0.id=? or c1_0.id=?)
delete from chest c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- ChestCalls.dropByName [there, there empty, gone]
delete from chest_chest_part to_delete_ where to_delete_.chest_id in (select c1_0.id from chest c1_0 where c1_0.name=?)
delete from chest c1_0 where c1_0.name=?
-- flush
-- ChestCalls.existsById [there, there empty, loaded, gone]
select count(*) from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.find [there, there empty, gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.find [loaded]
-- flush
-- ChestCalls.findAll [there, there empty, gone]
select c1_0.id,c1_0.name from chest c1_0
-- flush
-- ChestCalls.findAllById [there, there empty, loaded, gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id in (?,?)
-- flush
-- ChestCalls.findAllSorted [there, there empty, gone]
select c1_0.id,c1_0.name from chest c1_0 order by c1_0.name
-- flush
-- ChestCalls.findAndDelete [there]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.findAndDelete [there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
-- ChestCalls.findAndDelete [loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.findAndDelete [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- ChestCalls.findAndSave [there, there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
update chest set name=? where id=?
-- ChestCalls.findAndSave [loaded]
-- flush
update chest set name=? where id=?
-- ChestCalls.findAndSave [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- ChestCalls.findById [there, there empty, gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.findById [loaded]
-- flush
-- ChestCalls.findPage [there, there empty]
select c1_0.id,c1_0.name from chest c1_0 offset ? rows fetch first ? rows only
select count(c1_0.id) from chest c1_0
-- flush
-- ChestCalls.findPage [gone]
select c1_0.id,c1_0.name from chest c1_0 offset ? rows fetch first ? rows only
-- flush
-- ChestCalls.findTwice [there, there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.findTwice [loaded]
-- flush
-- ChestCalls.findTwice [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- flush
-- ChestCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ChestCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ChestCalls.merge [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.merge [new empty]
insert into chest (name) values (?)
-- flush
-- ChestCalls.merge [same, same empty, unread]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
-- flush
-- ChestCalls.merge [changed]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.merge [changed empty]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.merge [loaded]
-- flush
-- ChestCalls.merge [loaded changed]
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.merge [gone]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- ChestCalls.persist [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.persist [new empty]
insert into chest (name) values (?)
-- flush
-- ChestCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- ChestCalls.persist [loaded]
-- flush
-- ChestCalls.persist [loaded changed]
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.remove [new, new empty]
-- flush
-- ChestCalls.remove [same, loaded]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.remove [same empty, changed empty]
-- flush
delete from chest where id=?
-- ChestCalls.remove [changed, loaded changed]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.remove [gone]
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
-- fails with StaleObjectStateException
-- ChestCalls.remove [unread]
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.removeByName [there]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest_chest_part where chest_id=?
delete from chest_part where id=?
delete from chest_part where id=?
delete from chest where id=?
-- ChestCalls.removeByName [there empty]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
select p1_0.chest_id,p1_1.id,p1_1.name from chest_chest_part p1_0 join chest_part p1_1 on p1_1.id=p1_0.parts_id where p1_0.chest_id=?
-- flush
delete from chest where id=?
-- ChestCalls.removeByName [gone]
select c1_0.id,c1_0.name from chest c1_0 where c1_0.name=?
-- flush
-- ChestCalls.save [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.save [new empty]
insert into chest (name) values (?)
-- flush
-- ChestCalls.save [same, same empty, unread]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
-- flush
-- ChestCalls.save [changed]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.save [changed empty]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.save [loaded]
-- flush
-- ChestCalls.save [loaded changed]
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.save [gone]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- ChestCalls.saveAll [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveAll [new empty]
insert into chest (name) values (?)
insert into chest (name) values (?)
-- flush
-- ChestCalls.saveAll [same, same empty, unread]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
-- flush
-- ChestCalls.saveAll [changed]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveAll [changed empty]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest set name=? where id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveAll [loaded]
-- flush
-- ChestCalls.saveAll [loaded changed]
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveAll [gone]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- ChestCalls.saveAndFlush [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- flush
-- ChestCalls.saveAndFlush [new empty]
insert into chest (name) values (?)
-- flush
-- ChestCalls.saveAndFlush [same, same empty, unread]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
-- flush
-- ChestCalls.saveAndFlush [changed]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- flush
-- ChestCalls.saveAndFlush [changed empty]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
update chest set name=? where id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- flush
-- ChestCalls.saveAndFlush [loaded]
-- flush
-- ChestCalls.saveAndFlush [loaded changed]
insert into chest_part (name) values (?)
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- flush
-- ChestCalls.saveAndFlush [gone]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- ChestCalls.saveTwice [new]
insert into chest (name) values (?)
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveTwice [new empty]
insert into chest (name) values (?)
-- flush
-- ChestCalls.saveTwice [same, same empty, unread]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
-- flush
-- ChestCalls.saveTwice [changed]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveTwice [changed empty]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
insert into chest_part (name) values (?)
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveTwice [loaded]
-- flush
-- ChestCalls.saveTwice [loaded changed]
insert into chest_part (name) values (?)
-- flush
update chest set name=? where id=?
update chest_part set name=? where id=?
delete from chest_chest_part where chest_id=?
insert into chest_chest_part (chest_id,parts_id) values (?,?)
insert into chest_chest_part (chest_id,parts_id) values (?,?)
-- ChestCalls.saveTwice [gone]
select c1_0.id,c1_0.name,p1_0.chest_id,p1_1.id,p1_1.name from chest c1_0 left join chest_chest_part p1_0 on c1_0.id=p1_0.chest_id left join chest_part p1_1 on p1_1.id=p1_0.parts_id where c1_0.id=?
select c1_0.id,c1_0.name from chest c1_0 where c1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.count [there, there empty, gone]
select count(*) from person p1_0
-- flush
-- PersonCalls.delete [new, new empty]
-- flush
-- PersonCalls.delete [same, changed, unread, replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.delete [same empty, changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from person where id=?
-- PersonCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.delete [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.delete [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.delete [loaded replaced empty]
-- flush
delete from person where id=?
-- PersonCalls.deleteAll [there]
select p1_0.id,p1_0.name from person p1_0
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteAll [there empty]
select p1_0.id,p1_0.name from person p1_0
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteAll [gone]
select p1_0.id,p1_0.name from person p1_0
-- flush
-- PersonCalls.deleteAllById [there]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteAllById [there empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteAllById [loaded]
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteAllById [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.deleteAllByIdInBatch [there, loaded]
delete from person p1_0 where p1_0.id in (?,?)
-- fails with ConstraintViolationException
-- PersonCalls.deleteAllByIdInBatch [there empty, gone]
delete from person p1_0 where p1_0.id in (?,?)
-- flush
-- PersonCalls.deleteAllInBatch [there]
delete from person p1_0
-- fails with ConstraintViolationException
-- PersonCalls.deleteAllInBatch [there empty, gone]
delete from person p1_0
-- flush
-- PersonCalls.deleteById [there]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteById [there empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from person where id=?
-- PersonCalls.deleteById [loaded]
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteById [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.deleteByName [there]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteByName [there empty]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from person where id=?
-- PersonCalls.deleteByName [gone]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
-- flush
-- PersonCalls.deleteThese [new, new empty]
-- flush
-- PersonCalls.deleteThese [same, changed, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteThese [same empty, changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteThese [loaded, loaded changed]
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteThese [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.deleteThese [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from profile where id=?
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteThese [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
delete from profile where id=?
delete from person where id=?
delete from profile where id=?
delete from person where id=?
-- PersonCalls.deleteThese [loaded replaced]
-- flush
delete from profile where id=?
delete from profile where id=?
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteThese [loaded replaced empty]
-- flush
delete from person where id=?
delete from person where id=?
-- PersonCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- PersonCalls.deleteTheseInBatch [same, changed, loaded, unread, replaced, loaded replaced]
delete from person p1_0 where p1_0.id=? or p1_0.id=?
-- fails with ConstraintViolationException
-- PersonCalls.deleteTheseInBatch [same empty, changed empty, gone, replaced empty]
delete from person p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- PersonCalls.deleteTheseInBatch [loaded changed]
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
delete from person p1_0 where p1_0.id=? or p1_0.id=?
-- fails with ConstraintViolationException
-- PersonCalls.deleteTheseInBatch [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
insert into profile (person_id,text) values (?,?)
delete from person p1_0 where p1_0.id=? or p1_0.id=?
-- fails with ConstraintViolationException
-- PersonCalls.dropByName [there]
delete from person p1_0 where p1_0.name=?
-- fails with ConstraintViolationException
-- PersonCalls.dropByName [there empty, gone]
delete from person p1_0 where p1_0.name=?
-- flush
-- PersonCalls.existsById [there, there empty, loaded, gone]
select count(*) from person p1_0 where p1_0.id=?
-- flush
-- PersonCalls.find [there, there empty, gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.find [loaded]
-- flush
-- PersonCalls.findAll [there, there empty]
select p1_0.id,p1_0.name from person p1_0
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
-- PersonCalls.findAll [gone]
select p1_0.id,p1_0.name from person p1_0
-- flush
-- PersonCalls.findAllById [there, there empty]
select p1_0.id,p1_0.name from person p1_0 where p1_0.id in (?,?)
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
-- PersonCalls.findAllById [loaded, gone]
select p1_0.id,p1_0.name from person p1_0 where p1_0.id in (?,?)
-- flush
-- PersonCalls.findAllSorted [there, there empty]
select p1_0.id,p1_0.name from person p1_0 order by p1_0.name
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
-- PersonCalls.findAllSorted [gone]
select p1_0.id,p1_0.name from person p1_0 order by p1_0.name
-- flush
-- PersonCalls.findAndDelete [there]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.findAndDelete [there empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from person where id=?
-- PersonCalls.findAndDelete [loaded]
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.findAndDelete [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with NoSuchElementException
-- PersonCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update person set name=? where id=?
-- PersonCalls.findAndSave [loaded]
-- flush
update person set name=? where id=?
-- PersonCalls.findAndSave [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with NoSuchElementException
-- PersonCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.findById [loaded]
-- flush
-- PersonCalls.findPage [there, there empty]
select p1_0.id,p1_0.name from person p1_0 offset ? rows fetch first ? rows only
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
select count(p1_0.id) from person p1_0
-- flush
-- PersonCalls.findPage [gone]
select p1_0.id,p1_0.name from person p1_0 offset ? rows fetch first ? rows only
-- flush
-- PersonCalls.findTwice [there, there empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.findTwice [loaded]
-- flush
-- PersonCalls.findTwice [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PersonCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PersonCalls.merge [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.merge [new empty]
insert into person (name) values (?)
-- flush
-- PersonCalls.merge [same, same empty, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.merge [changed]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.merge [changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update person set name=? where id=?
-- PersonCalls.merge [loaded]
-- flush
-- PersonCalls.merge [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.merge [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.merge [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
-- PersonCalls.merge [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.merge [loaded replaced]
-- flush
delete from profile where id=?
-- PersonCalls.merge [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.persist [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.persist [new empty]
insert into person (name) values (?)
-- flush
-- PersonCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- PersonCalls.persist [loaded]
-- flush
-- PersonCalls.persist [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.persist [loaded replaced]
-- flush
delete from profile where id=?
-- PersonCalls.persist [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.remove [new, new empty]
-- flush
-- PersonCalls.remove [same, changed, loaded, loaded changed, unread, loaded replaced]
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.remove [same empty, changed empty, replaced empty, loaded replaced empty]
-- flush
delete from person where id=?
-- PersonCalls.remove [gone]
-- flush
delete from profile where id=?
-- fails with StaleObjectStateException
-- PersonCalls.remove [replaced]
-- flush
delete from person where id=?
-- fails with JdbcSQLIntegrityConstraintViolationException
-- PersonCalls.removeByName [there]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from profile where id=?
delete from person where id=?
-- PersonCalls.removeByName [there empty]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.person_id=?
-- flush
delete from person where id=?
-- PersonCalls.removeByName [gone]
select p1_0.id,p1_0.name from person p1_0 where p1_0.name=?
-- flush
-- PersonCalls.save [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.save [new empty]
insert into person (name) values (?)
-- flush
-- PersonCalls.save [same, same empty, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.save [changed]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.save [changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update person set name=? where id=?
-- PersonCalls.save [loaded]
-- flush
-- PersonCalls.save [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.save [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.save [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
-- PersonCalls.save [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.save [loaded replaced]
-- flush
delete from profile where id=?
-- PersonCalls.save [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAll [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAll [new empty]
insert into person (name) values (?)
insert into person (name) values (?)
-- flush
-- PersonCalls.saveAll [same, same empty, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.saveAll [changed]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.saveAll [changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update person set name=? where id=?
update person set name=? where id=?
-- PersonCalls.saveAll [loaded]
-- flush
-- PersonCalls.saveAll [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.saveAll [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.saveAll [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
delete from profile where id=?
-- PersonCalls.saveAll [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAll [loaded replaced]
-- flush
delete from profile where id=?
delete from profile where id=?
-- PersonCalls.saveAll [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAndFlush [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAndFlush [new empty]
insert into person (name) values (?)
-- flush
-- PersonCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.saveAndFlush [changed]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- flush
-- PersonCalls.saveAndFlush [changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
update person set name=? where id=?
-- flush
-- PersonCalls.saveAndFlush [loaded]
-- flush
-- PersonCalls.saveAndFlush [loaded changed]
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- flush
-- PersonCalls.saveAndFlush [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.saveAndFlush [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
delete from profile where id=?
-- flush
-- PersonCalls.saveAndFlush [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveAndFlush [loaded replaced]
delete from profile where id=?
-- flush
-- PersonCalls.saveAndFlush [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveTwice [new]
insert into person (name) values (?)
insert into profile (person_id,text) values (?,?)
-- flush
-- PersonCalls.saveTwice [new empty]
insert into person (name) values (?)
-- flush
-- PersonCalls.saveTwice [same, same empty, unread]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
-- PersonCalls.saveTwice [changed]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.saveTwice [changed empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
update person set name=? where id=?
-- PersonCalls.saveTwice [loaded]
-- flush
-- PersonCalls.saveTwice [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update person set name=? where id=?
-- PersonCalls.saveTwice [gone]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- fails with OptimisticLockException
-- PersonCalls.saveTwice [replaced]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
-- flush
delete from profile where id=?
-- PersonCalls.saveTwice [replaced empty]
select p1_0.id,p1_0.name,p2_0.id,p2_0.text from person p1_0 left join profile p2_0 on p1_0.id=p2_0.person_id where p1_0.id=?
insert into profile (person_id,text) values (?,?)
insert into profile (person_id,text) values (?,?)
-- fails with ConstraintViolationException
-- PersonCalls.saveTwice [loaded replaced]
-- flush
delete from profile where id=?
-- PersonCalls.saveTwice [loaded replaced empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.count [there, there empty, gone]
select count(*) from profile p1_0
-- flush
-- ProfileCalls.delete [new, new empty]
-- flush
-- ProfileCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
delete from profile where id=?
-- ProfileCalls.delete [loaded, loaded changed]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.delete [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.deleteAll [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0
-- flush
delete from profile where id=?
delete from profile where id=?
-- ProfileCalls.deleteAll [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0
-- flush
-- ProfileCalls.deleteAllById [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
delete from profile where id=?
delete from profile where id=?
-- ProfileCalls.deleteAllById [loaded]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.deleteAllById [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from profile p1_0 where p1_0.id in (?,?)
-- flush
-- ProfileCalls.deleteAllInBatch [there, there empty, gone]
delete from profile p1_0
-- flush
-- ProfileCalls.deleteById [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
delete from profile where id=?
-- ProfileCalls.deleteById [loaded]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.deleteById [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.deleteByName [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.text=?
-- flush
delete from profile where id=?
-- ProfileCalls.deleteByName [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.text=?
-- flush
-- ProfileCalls.deleteThese [new, new empty]
-- flush
-- ProfileCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
delete from profile where id=?
delete from profile where id=?
-- ProfileCalls.deleteThese [loaded, loaded changed]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.deleteThese [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ProfileCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from profile p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- ProfileCalls.deleteTheseInBatch [loaded changed]
update profile set person_id=?,text=? where id=?
update profile set person_id=?,text=? where id=?
delete from profile p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- ProfileCalls.dropByName [there, there empty, gone]
delete from profile p1_0 where p1_0.text=?
-- flush
-- ProfileCalls.existsById [there, there empty, loaded, gone]
select count(*) from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.find [there, there empty, gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.find [loaded]
-- flush
-- ProfileCalls.findAll [there, there empty, gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0
-- flush
-- ProfileCalls.findAllById [there, there empty, loaded, gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id in (?,?)
-- flush
-- ProfileCalls.findAllSorted [there, there empty, gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 order by p1_0.text
-- flush
-- ProfileCalls.findAndDelete [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
delete from profile where id=?
-- ProfileCalls.findAndDelete [loaded]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.findAndDelete [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- ProfileCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.findAndSave [loaded]
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.findAndSave [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- ProfileCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.findById [loaded]
-- flush
-- ProfileCalls.findPage [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 offset ? rows fetch first ? rows only
select count(p1_0.id) from profile p1_0
-- flush
-- ProfileCalls.findPage [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 offset ? rows fetch first ? rows only
-- flush
-- ProfileCalls.findTwice [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.findTwice [loaded]
-- flush
-- ProfileCalls.findTwice [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ProfileCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ProfileCalls.merge [new, new empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.merge [same, same empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.merge [changed, changed empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.merge [loaded]
-- flush
-- ProfileCalls.merge [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.merge [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ProfileCalls.persist [new, new empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- ProfileCalls.persist [loaded]
-- flush
-- ProfileCalls.persist [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.remove [new, new empty]
-- flush
-- ProfileCalls.remove [same, same empty, changed, changed empty, unread]
-- flush
delete from profile where id=?
-- ProfileCalls.remove [loaded, loaded changed]
-- flush
-- fails with ObjectDeletedException
-- ProfileCalls.remove [gone]
-- flush
delete from profile where id=?
-- fails with StaleObjectStateException
-- ProfileCalls.removeByName [there, there empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.text=?
-- flush
delete from profile where id=?
-- ProfileCalls.removeByName [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.text=?
-- flush
-- ProfileCalls.save [new, new empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.save [same, same empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.save [changed, changed empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.save [loaded]
-- flush
-- ProfileCalls.save [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.save [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ProfileCalls.saveAll [new, new empty]
insert into profile (person_id,text) values (?,?)
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.saveAll [same, same empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.saveAll [changed, changed empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
update profile set person_id=?,text=? where id=?
-- ProfileCalls.saveAll [loaded]
-- flush
-- ProfileCalls.saveAll [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
update profile set person_id=?,text=? where id=?
-- ProfileCalls.saveAll [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ProfileCalls.saveAndFlush [new, new empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.saveAndFlush [changed, changed empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
update profile set person_id=?,text=? where id=?
-- flush
-- ProfileCalls.saveAndFlush [loaded]
-- flush
-- ProfileCalls.saveAndFlush [loaded changed]
update profile set person_id=?,text=? where id=?
-- flush
-- ProfileCalls.saveAndFlush [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ProfileCalls.saveTwice [new, new empty]
insert into profile (person_id,text) values (?,?)
-- flush
-- ProfileCalls.saveTwice [same, same empty, unread]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
-- ProfileCalls.saveTwice [changed, changed empty]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.saveTwice [loaded]
-- flush
-- ProfileCalls.saveTwice [loaded changed]
-- flush
update profile set person_id=?,text=? where id=?
-- ProfileCalls.saveTwice [gone]
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
select p1_0.id,p1_0.person_id,p1_0.text from profile p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.count [there, there empty, gone]
select count(*) from parcel p1_0
-- flush
-- ParcelCalls.delete [new, new empty]
-- flush
-- ParcelCalls.delete [same, changed, unread]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.delete [same empty, changed empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
delete from parcel where id=?
-- ParcelCalls.delete [loaded, loaded changed]
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.delete [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.delete [replaced, replaced empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
insert into address (city) values (?)
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.delete [loaded replaced, loaded replaced empty]
-- flush
delete from parcel where id=?
-- ParcelCalls.deleteAll [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteAll [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0
-- flush
delete from parcel where id=?
delete from parcel where id=?
-- ParcelCalls.deleteAll [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0
-- flush
-- ParcelCalls.deleteAllById [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteAllById [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
delete from parcel where id=?
delete from parcel where id=?
-- ParcelCalls.deleteAllById [loaded]
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteAllById [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from parcel p1_0 where p1_0.id in (?,?)
-- flush
-- ParcelCalls.deleteAllInBatch [there, there empty, gone]
delete from parcel p1_0
-- flush
-- ParcelCalls.deleteById [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteById [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
delete from parcel where id=?
-- ParcelCalls.deleteById [loaded]
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteById [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.deleteByName [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteByName [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
-- flush
delete from parcel where id=?
-- ParcelCalls.deleteByName [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
-- flush
-- ParcelCalls.deleteThese [new, new empty]
-- flush
-- ParcelCalls.deleteThese [same, changed, unread]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteThese [same empty, changed empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
delete from parcel where id=?
delete from parcel where id=?
-- ParcelCalls.deleteThese [loaded, loaded changed]
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteThese [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.deleteThese [replaced, replaced empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
insert into address (city) values (?)
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
insert into address (city) values (?)
-- flush
delete from parcel where id=?
delete from address where id=?
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.deleteThese [loaded replaced, loaded replaced empty]
-- flush
delete from parcel where id=?
delete from parcel where id=?
-- ParcelCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ParcelCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from parcel p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- ParcelCalls.deleteTheseInBatch [loaded changed]
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
delete from parcel p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- ParcelCalls.deleteTheseInBatch [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
insert into address (city) values (?)
update parcel set address_id=?,name=? where id=?
update parcel set address_id=?,name=? where id=?
delete from parcel p1_0 where p1_0.id=? or p1_0.id=?
-- flush
-- ParcelCalls.dropByName [there, there empty, gone]
delete from parcel p1_0 where p1_0.name=?
-- flush
-- ParcelCalls.existsById [there, there empty, loaded, gone]
select count(*) from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.find [there, there empty, gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.find [loaded]
-- flush
-- ParcelCalls.findAll [there, there empty, gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0
-- flush
-- ParcelCalls.findAllById [there, there empty, loaded, gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id in (?,?)
-- flush
-- ParcelCalls.findAllSorted [there, there empty, gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 order by p1_0.name
-- flush
-- ParcelCalls.findAndDelete [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.findAndDelete [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
delete from parcel where id=?
-- ParcelCalls.findAndDelete [loaded]
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.findAndDelete [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- ParcelCalls.findAndSave [there, there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.findAndSave [loaded]
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.findAndSave [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with NoSuchElementException
-- ParcelCalls.findById [there, there empty, gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.findById [loaded]
-- flush
-- ParcelCalls.findPage [there, there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 offset ? rows fetch first ? rows only
select count(p1_0.id) from parcel p1_0
-- flush
-- ParcelCalls.findPage [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 offset ? rows fetch first ? rows only
-- flush
-- ParcelCalls.findTwice [there, there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.findTwice [loaded]
-- flush
-- ParcelCalls.findTwice [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- flush
-- ParcelCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ParcelCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ParcelCalls.merge [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.merge [new empty]
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.merge [same, same empty, unread]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
-- ParcelCalls.merge [changed]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.merge [changed empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.merge [loaded]
-- flush
-- ParcelCalls.merge [loaded changed]
-- flush
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- ParcelCalls.merge [gone]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.merge [replaced, replaced empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.merge [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.persist [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.persist [new empty]
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- ParcelCalls.persist [loaded]
-- flush
-- ParcelCalls.persist [loaded changed]
-- flush
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- ParcelCalls.persist [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.remove [new, new empty]
-- flush
-- ParcelCalls.remove [same, changed, loaded, loaded changed]
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.remove [same empty, changed empty, loaded replaced, loaded replaced empty]
-- flush
delete from parcel where id=?
-- ParcelCalls.remove [gone]
-- flush
delete from parcel where id=?
-- fails with StaleObjectStateException
-- ParcelCalls.remove [unread]
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.remove [replaced, replaced empty]
-- flush
-- fails with TransientObjectException
-- ParcelCalls.removeByName [there]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
select a1_0.id,a1_0.city from address a1_0 where a1_0.id=?
-- flush
delete from parcel where id=?
delete from address where id=?
-- ParcelCalls.removeByName [there empty]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
-- flush
delete from parcel where id=?
-- ParcelCalls.removeByName [gone]
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.name=?
-- flush
-- ParcelCalls.save [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.save [new empty]
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.save [same, same empty, unread]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
-- ParcelCalls.save [changed]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.save [changed empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.save [loaded]
-- flush
-- ParcelCalls.save [loaded changed]
-- flush
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- ParcelCalls.save [gone]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.save [replaced, replaced empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.save [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveAll [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveAll [new empty]
insert into parcel (address_id,name) values (?,?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveAll [same, same empty, unread]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
-- ParcelCalls.saveAll [changed]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveAll [changed empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update parcel set address_id=?,name=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveAll [loaded]
-- flush
-- ParcelCalls.saveAll [loaded changed]
-- flush
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- ParcelCalls.saveAll [gone]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.saveAll [replaced, replaced empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveAll [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveAndFlush [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveAndFlush [new empty]
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveAndFlush [same, same empty, unread]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
-- ParcelCalls.saveAndFlush [changed]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
-- flush
-- ParcelCalls.saveAndFlush [changed empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
update parcel set address_id=?,name=? where id=?
-- flush
-- ParcelCalls.saveAndFlush [loaded]
-- flush
-- ParcelCalls.saveAndFlush [loaded changed]
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- flush
-- ParcelCalls.saveAndFlush [gone]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.saveAndFlush [replaced, replaced empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
update parcel set address_id=?,name=? where id=?
-- flush
-- ParcelCalls.saveAndFlush [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
update parcel set address_id=?,name=? where id=?
-- flush
-- ParcelCalls.saveTwice [new]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveTwice [new empty]
insert into parcel (address_id,name) values (?,?)
-- flush
-- ParcelCalls.saveTwice [same, same empty, unread]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
-- ParcelCalls.saveTwice [changed]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update address set city=? where id=?
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveTwice [changed empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveTwice [loaded]
-- flush
-- ParcelCalls.saveTwice [loaded changed]
-- flush
update parcel set address_id=?,name=? where id=?
update address set city=? where id=?
-- ParcelCalls.saveTwice [gone]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
select p1_0.id,p1_0.address_id,p1_0.name from parcel p1_0 where p1_0.id=?
-- fails with OptimisticLockException
-- ParcelCalls.saveTwice [replaced, replaced empty]
select p1_0.id,a1_0.id,a1_0.city,p1_0.name from parcel p1_0 left join address a1_0 on a1_0.id=p1_0.address_id where p1_0.id=?
insert into address (city) values (?)
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- ParcelCalls.saveTwice [loaded replaced, loaded replaced empty]
insert into address (city) values (?)
-- flush
update parcel set address_id=?,name=? where id=?
-- LetterCalls.count [there, there empty, gone]
select count(*) from letter l1_0
-- flush
-- LetterCalls.delete [new, new empty]
-- flush
-- LetterCalls.delete [same, same empty, changed, changed empty, unread, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
delete from letter where id=?
-- LetterCalls.delete [loaded, loaded changed, loaded replaced, loaded replaced empty]
-- flush
delete from letter where id=?
-- LetterCalls.delete [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.deleteAll [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0
-- flush
delete from letter where id=?
delete from letter where id=?
-- LetterCalls.deleteAll [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0
-- flush
-- LetterCalls.deleteAllById [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
delete from letter where id=?
delete from letter where id=?
-- LetterCalls.deleteAllById [loaded]
-- flush
delete from letter where id=?
delete from letter where id=?
-- LetterCalls.deleteAllById [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from letter l1_0 where l1_0.id in (?,?)
-- flush
-- LetterCalls.deleteAllInBatch [there, there empty, gone]
delete from letter l1_0
-- flush
-- LetterCalls.deleteById [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
delete from letter where id=?
-- LetterCalls.deleteById [loaded]
-- flush
delete from letter where id=?
-- LetterCalls.deleteById [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.deleteByName [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.name=?
-- flush
delete from letter where id=?
-- LetterCalls.deleteByName [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.name=?
-- flush
-- LetterCalls.deleteThese [new, new empty]
-- flush
-- LetterCalls.deleteThese [same, same empty, changed, changed empty, unread, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
delete from letter where id=?
delete from letter where id=?
-- LetterCalls.deleteThese [loaded, loaded changed, loaded replaced, loaded replaced empty]
-- flush
delete from letter where id=?
delete from letter where id=?
-- LetterCalls.deleteThese [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- LetterCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread, replaced, replaced empty]
delete from letter l1_0 where l1_0.id=? or l1_0.id=?
-- flush
-- LetterCalls.deleteTheseInBatch [loaded changed, loaded replaced, loaded replaced empty]
update letter set address_id=?,name=? where id=?
update letter set address_id=?,name=? where id=?
delete from letter l1_0 where l1_0.id=? or l1_0.id=?
-- flush
-- LetterCalls.dropByName [there, there empty, gone]
delete from letter l1_0 where l1_0.name=?
-- flush
-- LetterCalls.existsById [there, there empty, loaded, gone]
select count(*) from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.find [there, there empty, gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.find [loaded]
-- flush
-- LetterCalls.findAll [there, there empty, gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0
-- flush
-- LetterCalls.findAllById [there, there empty, loaded, gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id in (?,?)
-- flush
-- LetterCalls.findAllSorted [there, there empty, gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 order by l1_0.name
-- flush
-- LetterCalls.findAndDelete [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
delete from letter where id=?
-- LetterCalls.findAndDelete [loaded]
-- flush
delete from letter where id=?
-- LetterCalls.findAndDelete [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LetterCalls.findAndSave [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.findAndSave [loaded]
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.findAndSave [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with NoSuchElementException
-- LetterCalls.findById [there, there empty, gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.findById [loaded]
-- flush
-- LetterCalls.findPage [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 offset ? rows fetch first ? rows only
select count(l1_0.id) from letter l1_0
-- flush
-- LetterCalls.findPage [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 offset ? rows fetch first ? rows only
-- flush
-- LetterCalls.findTwice [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.findTwice [loaded]
-- flush
-- LetterCalls.findTwice [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.getReference [there, there empty, loaded, gone]
-- flush
-- LetterCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- LetterCalls.merge [new]
insert into letter (address_id,name) values (?,?)
-- flush
-- fails with TransientObjectException
-- LetterCalls.merge [new empty]
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.merge [same, same empty, unread]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.merge [changed, changed empty, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.merge [loaded]
-- flush
-- LetterCalls.merge [loaded changed, loaded replaced, loaded replaced empty]
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.merge [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LetterCalls.persist [new]
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.persist [new empty]
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty, loaded replaced, loaded replaced empty]
-- fails with EntityExistsException
-- LetterCalls.persist [loaded]
-- flush
-- LetterCalls.persist [loaded changed]
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.remove [new, new empty]
-- flush
-- LetterCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread, replaced, replaced empty, loaded replaced, loaded replaced empty]
-- flush
delete from letter where id=?
-- LetterCalls.remove [gone]
-- flush
delete from letter where id=?
-- fails with StaleObjectStateException
-- LetterCalls.removeByName [there, there empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.name=?
-- flush
delete from letter where id=?
-- LetterCalls.removeByName [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.name=?
-- flush
-- LetterCalls.save [new]
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.save [new empty]
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.save [same, same empty, unread]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.save [changed, changed empty, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.save [loaded]
-- flush
-- LetterCalls.save [loaded changed, loaded replaced, loaded replaced empty]
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.save [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LetterCalls.saveAll [new]
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveAll [new empty]
insert into letter (address_id,name) values (?,?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveAll [same, same empty, unread]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.saveAll [changed, changed empty, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
update letter set address_id=?,name=? where id=?
update letter set address_id=?,name=? where id=?
-- LetterCalls.saveAll [loaded]
-- flush
-- LetterCalls.saveAll [loaded changed, loaded replaced, loaded replaced empty]
-- flush
update letter set address_id=?,name=? where id=?
update letter set address_id=?,name=? where id=?
-- LetterCalls.saveAll [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LetterCalls.saveAndFlush [new]
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveAndFlush [new empty]
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveAndFlush [same, same empty, unread]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.saveAndFlush [changed, changed empty, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
update letter set address_id=?,name=? where id=?
-- flush
-- LetterCalls.saveAndFlush [loaded]
-- flush
-- LetterCalls.saveAndFlush [loaded changed, loaded replaced, loaded replaced empty]
update letter set address_id=?,name=? where id=?
-- flush
-- LetterCalls.saveAndFlush [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- LetterCalls.saveTwice [new]
insert into address (city) values (?)
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveTwice [new empty]
insert into letter (address_id,name) values (?,?)
-- flush
-- LetterCalls.saveTwice [same, same empty, unread]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
-- LetterCalls.saveTwice [changed, changed empty, replaced, replaced empty]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.saveTwice [loaded]
-- flush
-- LetterCalls.saveTwice [loaded changed, loaded replaced, loaded replaced empty]
-- flush
update letter set address_id=?,name=? where id=?
-- LetterCalls.saveTwice [gone]
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
select l1_0.id,l1_0.address_id,l1_0.name from letter l1_0 where l1_0.id=?
-- fails with OptimisticLockException
-- PermitCalls.count [there, there empty, gone]
select count(*) from permit p1_0
-- flush
-- PermitCalls.delete [new, new empty]
-- flush
-- PermitCalls.delete [same, same empty, changed, changed empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
delete from permit where owner_id=?
-- PermitCalls.delete [loaded, loaded changed]
-- flush
delete from permit where owner_id=?
-- PermitCalls.delete [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.deleteAll [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0
-- flush
delete from permit where owner_id=?
delete from permit where owner_id=?
-- PermitCalls.deleteAll [gone]
select p1_0.owner_id,p1_0.name from permit p1_0
-- flush
-- PermitCalls.deleteAllById [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
delete from permit where owner_id=?
delete from permit where owner_id=?
-- PermitCalls.deleteAllById [loaded]
-- flush
delete from permit where owner_id=?
delete from permit where owner_id=?
-- PermitCalls.deleteAllById [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.deleteAllByIdInBatch [there, there empty, loaded, gone]
delete from permit p1_0 where p1_0.owner_id in (?,?)
-- flush
-- PermitCalls.deleteAllInBatch [there, there empty, gone]
delete from permit p1_0
-- flush
-- PermitCalls.deleteById [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
delete from permit where owner_id=?
-- PermitCalls.deleteById [loaded]
-- flush
delete from permit where owner_id=?
-- PermitCalls.deleteById [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.deleteByName [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.name=?
-- flush
delete from permit where owner_id=?
-- PermitCalls.deleteByName [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.name=?
-- flush
-- PermitCalls.deleteThese [new, new empty]
-- flush
-- PermitCalls.deleteThese [same, same empty, changed, changed empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
delete from permit where owner_id=?
delete from permit where owner_id=?
-- PermitCalls.deleteThese [loaded, loaded changed]
-- flush
delete from permit where owner_id=?
delete from permit where owner_id=?
-- PermitCalls.deleteThese [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- PermitCalls.deleteTheseInBatch [same, same empty, changed, changed empty, loaded, gone, unread]
delete from permit p1_0 where p1_0.owner_id=? or p1_0.owner_id=?
-- flush
-- PermitCalls.deleteTheseInBatch [loaded changed]
update permit set name=? where owner_id=?
update permit set name=? where owner_id=?
delete from permit p1_0 where p1_0.owner_id=? or p1_0.owner_id=?
-- flush
-- PermitCalls.dropByName [there, there empty, gone]
delete from permit p1_0 where p1_0.name=?
-- flush
-- PermitCalls.existsById [there, there empty, loaded, gone]
select count(*) from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.find [there, there empty, gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.find [loaded]
-- flush
-- PermitCalls.findAll [there, there empty, gone]
select p1_0.owner_id,p1_0.name from permit p1_0
-- flush
-- PermitCalls.findAllById [there, there empty, loaded, gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id in (?,?)
-- flush
-- PermitCalls.findAllSorted [there, there empty, gone]
select p1_0.owner_id,p1_0.name from permit p1_0 order by p1_0.name
-- flush
-- PermitCalls.findAndDelete [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
delete from permit where owner_id=?
-- PermitCalls.findAndDelete [loaded]
-- flush
delete from permit where owner_id=?
-- PermitCalls.findAndDelete [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with NoSuchElementException
-- PermitCalls.findAndSave [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.findAndSave [loaded]
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.findAndSave [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with NoSuchElementException
-- PermitCalls.findById [there, there empty, gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.findById [loaded]
-- flush
-- PermitCalls.findPage [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 offset ? rows fetch first ? rows only
select count(p1_0.owner_id) from permit p1_0
-- flush
-- PermitCalls.findPage [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 offset ? rows fetch first ? rows only
-- flush
-- PermitCalls.findTwice [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.findTwice [loaded]
-- flush
-- PermitCalls.findTwice [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.getReference [there, there empty, loaded, gone]
-- flush
-- PermitCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- PermitCalls.merge [new, new empty]
-- flush
insert into permit (name,owner_id) values (?,?)
-- PermitCalls.merge [same, same empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.merge [changed, changed empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.merge [loaded]
-- flush
-- PermitCalls.merge [loaded changed]
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.merge [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with OptimisticLockException
-- PermitCalls.persist [new, new empty]
-- flush
insert into permit (name,owner_id) values (?,?)
-- PermitCalls.persist [same, same empty, changed, changed empty, gone, unread]
-- fails with EntityExistsException
-- PermitCalls.persist [loaded]
-- flush
-- PermitCalls.persist [loaded changed]
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.remove [new, new empty]
-- flush
-- PermitCalls.remove [same, same empty, changed, changed empty, loaded, loaded changed, unread]
-- flush
delete from permit where owner_id=?
-- PermitCalls.remove [gone]
-- flush
delete from permit where owner_id=?
-- fails with StaleObjectStateException
-- PermitCalls.removeByName [there, there empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.name=?
-- flush
delete from permit where owner_id=?
-- PermitCalls.removeByName [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.name=?
-- flush
-- PermitCalls.save [new, new empty]
-- flush
insert into permit (name,owner_id) values (?,?)
-- PermitCalls.save [same, same empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.save [changed, changed empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.save [loaded]
-- flush
-- PermitCalls.save [loaded changed]
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.save [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with OptimisticLockException
-- PermitCalls.saveAll [new, new empty]
-- flush
insert into permit (name,owner_id) values (?,?)
insert into permit (name,owner_id) values (?,?)
-- PermitCalls.saveAll [same, same empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.saveAll [changed, changed empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
update permit set name=? where owner_id=?
update permit set name=? where owner_id=?
-- PermitCalls.saveAll [loaded]
-- flush
-- PermitCalls.saveAll [loaded changed]
-- flush
update permit set name=? where owner_id=?
update permit set name=? where owner_id=?
-- PermitCalls.saveAll [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with OptimisticLockException
-- PermitCalls.saveAndFlush [new, new empty]
insert into permit (name,owner_id) values (?,?)
-- flush
-- PermitCalls.saveAndFlush [same, same empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.saveAndFlush [changed, changed empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
update permit set name=? where owner_id=?
-- flush
-- PermitCalls.saveAndFlush [loaded]
-- flush
-- PermitCalls.saveAndFlush [loaded changed]
update permit set name=? where owner_id=?
-- flush
-- PermitCalls.saveAndFlush [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with OptimisticLockException
-- PermitCalls.saveTwice [new, new empty]
-- flush
insert into permit (name,owner_id) values (?,?)
-- PermitCalls.saveTwice [same, same empty, unread]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
-- PermitCalls.saveTwice [changed, changed empty]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.saveTwice [loaded]
-- flush
-- PermitCalls.saveTwice [loaded changed]
-- flush
update permit set name=? where owner_id=?
-- PermitCalls.saveTwice [gone]
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
select p1_0.owner_id,p1_0.name from permit p1_0 where p1_0.owner_id=?
-- fails with OptimisticLockException
-- ChairCalls.count [there, there empty, gone]
select count(*) from chair c1_0
-- flush
-- ChairCalls.delete [new, new empty]
-- flush
-- ChairCalls.delete [same, changed, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.delete [same empty, changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair where id=?
-- ChairCalls.delete [loaded, loaded changed, loaded replaced]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.delete [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.delete [replaced]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.delete [replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.delete [loaded replaced empty]
-- flush
delete from chair where id=?
-- ChairCalls.deleteAll [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteAll [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair where id=?
delete from chair where id=?
-- ChairCalls.deleteAll [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
-- flush
-- ChairCalls.deleteAllById [there]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteAllById [there empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair where id=?
delete from chair where id=?
-- ChairCalls.deleteAllById [loaded]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteAllById [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.deleteAllByIdInBatch [there, loaded]
delete from chair c1_0 where c1_0.id in (?,?)
-- fails with ConstraintViolationException
-- ChairCalls.deleteAllByIdInBatch [there empty, gone]
delete from chair c1_0 where c1_0.id in (?,?)
-- flush
-- ChairCalls.deleteAllInBatch [there]
delete from chair c1_0
-- fails with ConstraintViolationException
-- ChairCalls.deleteAllInBatch [there empty, gone]
delete from chair c1_0
-- flush
-- ChairCalls.deleteById [there]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteById [there empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair where id=?
-- ChairCalls.deleteById [loaded]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteById [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.deleteByName [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteByName [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair where id=?
-- ChairCalls.deleteByName [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
-- flush
-- ChairCalls.deleteThese [new, new empty]
-- flush
-- ChairCalls.deleteThese [same, changed, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteThese [same empty, changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair where id=?
delete from chair where id=?
-- ChairCalls.deleteThese [loaded, loaded changed, loaded replaced]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteThese [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.deleteThese [replaced]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteThese [replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.deleteThese [loaded replaced empty]
-- flush
delete from chair where id=?
delete from chair where id=?
-- ChairCalls.deleteTheseInBatch [new, new empty]
-- fails with IllegalStateException
-- ChairCalls.deleteTheseInBatch [same, changed, loaded, unread, replaced]
delete from chair c1_0 where c1_0.id=? or c1_0.id=?
-- fails with ConstraintViolationException
-- ChairCalls.deleteTheseInBatch [same empty, changed empty, gone, replaced empty]
delete from chair c1_0 where c1_0.id=? or c1_0.id=?
-- flush
-- ChairCalls.deleteTheseInBatch [loaded changed]
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
delete from chair c1_0 where c1_0.id=? or c1_0.id=?
-- fails with ConstraintViolationException
-- ChairCalls.deleteTheseInBatch [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
update chair set maker_id=?,name=? where id=?
update chair set maker_id=?,name=? where id=?
delete from chair c1_0 where c1_0.id=? or c1_0.id=?
-- fails with ConstraintViolationException
-- ChairCalls.dropByName [there]
delete from chair c1_0 where c1_0.name=?
-- fails with ConstraintViolationException
-- ChairCalls.dropByName [there empty, gone]
delete from chair c1_0 where c1_0.name=?
-- flush
-- ChairCalls.existsById [there, there empty, loaded, gone]
select count(*) from chair c1_0 where c1_0.id=?
-- flush
-- ChairCalls.find [there, there empty, gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.find [loaded]
-- flush
-- ChairCalls.findAll [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAll [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAll [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0
-- flush
-- ChairCalls.findAllById [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.id in (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAllById [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.id in (?,?)
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAllById [loaded, gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.id in (?,?)
-- flush
-- ChairCalls.findAllSorted [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 order by c1_0.name
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAllSorted [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 order by c1_0.name
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
-- ChairCalls.findAllSorted [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 order by c1_0.name
-- flush
-- ChairCalls.findAndDelete [there]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.findAndDelete [there empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
delete from chair where id=?
-- ChairCalls.findAndDelete [loaded]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.findAndDelete [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with NoSuchElementException
-- ChairCalls.findAndSave [there, there empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.findAndSave [loaded]
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.findAndSave [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with NoSuchElementException
-- ChairCalls.findById [there, there empty, gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.findById [loaded]
-- flush
-- ChairCalls.findPage [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 offset ? rows fetch first ? rows only
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select count(c1_0.id) from chair c1_0
-- flush
-- ChairCalls.findPage [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 offset ? rows fetch first ? rows only
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
select count(c1_0.id) from chair c1_0
-- flush
-- ChairCalls.findPage [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 offset ? rows fetch first ? rows only
-- flush
-- ChairCalls.findTwice [there, there empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.findTwice [loaded]
-- flush
-- ChairCalls.findTwice [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.getReference [there, there empty, loaded, gone]
-- flush
-- ChairCalls.getReferenceById [there, there empty, loaded, gone]
-- flush
-- ChairCalls.merge [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.merge [new empty]
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.merge [same, same empty, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.merge [changed]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.merge [changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.merge [loaded]
-- flush
-- ChairCalls.merge [loaded changed]
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.merge [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with OptimisticLockException
-- ChairCalls.merge [replaced, replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.merge [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.persist [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.persist [new empty]
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.persist [same, same empty, changed, changed empty, gone, unread, replaced, replaced empty]
-- fails with EntityExistsException
-- ChairCalls.persist [loaded]
-- flush
-- ChairCalls.persist [loaded changed]
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.persist [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.remove [new, new empty]
-- flush
-- ChairCalls.remove [same, changed, loaded, loaded changed, unread, replaced, loaded replaced]
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.remove [same empty, changed empty, replaced empty, loaded replaced empty]
-- flush
delete from chair where id=?
-- ChairCalls.remove [gone]
-- flush
delete from chair_part where id=?
-- fails with StaleObjectStateException
-- ChairCalls.removeByName [there]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair_part where id=?
delete from chair_part where id=?
delete from chair where id=?
-- ChairCalls.removeByName [there empty]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
select p1_0.chair_id,p1_0.id,p1_0.height from chair_part p1_0 where p1_0.chair_id=?
-- flush
delete from chair where id=?
-- ChairCalls.removeByName [gone]
select c1_0.id,c1_0.maker_id,c1_0.name from chair c1_0 where c1_0.name=?
-- flush
-- ChairCalls.save [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.save [new empty]
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.save [same, same empty, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.save [changed]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.save [changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.save [loaded]
-- flush
-- ChairCalls.save [loaded changed]
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.save [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with OptimisticLockException
-- ChairCalls.save [replaced, replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.save [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveAll [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.saveAll [new empty]
insert into chair (maker_id,name) values (?,?)
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.saveAll [same, same empty, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.saveAll [changed]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.saveAll [changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveAll [loaded]
-- flush
-- ChairCalls.saveAll [loaded changed]
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.saveAll [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with OptimisticLockException
-- ChairCalls.saveAll [replaced, replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveAll [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveAndFlush [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.saveAndFlush [new empty]
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.saveAndFlush [same, same empty, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.saveAndFlush [changed]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- flush
-- ChairCalls.saveAndFlush [changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
update chair set maker_id=?,name=? where id=?
-- flush
-- ChairCalls.saveAndFlush [loaded]
-- flush
-- ChairCalls.saveAndFlush [loaded changed]
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- flush
-- ChairCalls.saveAndFlush [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with OptimisticLockException
-- ChairCalls.saveAndFlush [replaced, replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
update chair set maker_id=?,name=? where id=?
-- flush
-- ChairCalls.saveAndFlush [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
update chair set maker_id=?,name=? where id=?
-- flush
-- ChairCalls.saveTwice [new]
insert into chair (maker_id,name) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
insert into chair_part (chair_id,height) values (?,?)
-- flush
-- ChairCalls.saveTwice [new empty]
insert into chair (maker_id,name) values (?,?)
-- flush
-- ChairCalls.saveTwice [same, same empty, unread]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
-- ChairCalls.saveTwice [changed]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.saveTwice [changed empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveTwice [loaded]
-- flush
-- ChairCalls.saveTwice [loaded changed]
-- flush
update chair_part set chair_id=?,height=? where id=?
update chair set maker_id=?,name=? where id=?
update chair_part set chair_id=?,height=? where id=?
-- ChairCalls.saveTwice [gone]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
-- fails with OptimisticLockException
-- ChairCalls.saveTwice [replaced, replaced empty]
select c1_0.id,m1_0.id,m1_0.name,c1_0.name,p1_0.chair_id,p1_0.id,p1_0.height from chair c1_0 left join maker m1_0 on m1_0.id=c1_0.maker_id left join chair_part p1_0 on c1_0.id=p1_0.chair_id where c1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id=?
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
-- ChairCalls.saveTwice [loaded replaced, loaded replaced empty]
insert into chair_part (chair_id,height) values (?,?)
-- flush
update chair set maker_id=?,name=? where id=?
-- Flows.bookByStoredWriter [there, gone]
insert into writer (name) values (?)
insert into book (name) values (?)
-- flush
insert into book_writer (books_id,writers_id) values (?,?)
-- Flows.cartWithItem [there, gone]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
-- flush
-- Flows.cartWithOption [there, gone]
insert into cart (name) values (?)
insert into cart_item (amount,cart_id) values (?,?)
insert into cart_option (item_id,text) values (?,?)
-- flush
-- Flows.changeIfThere [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- Flows.changeIfThere [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- Flows.clearCart [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
-- flush
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
-- Flows.clearCart [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- Flows.deleteEach [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- Flows.deleteEach [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- Flows.deleteIfThere [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- Flows.deleteIfThere [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
-- Flows.deleteLowLamps [there, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id where dl1_0.height=1),delete_cte_desk_lamp (id) as (delete from desk_lamp dl1_0 where dl1_0.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp dl1_1 where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- Flows.deleteNamedUpperLamps [there, gone]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id where l1_0.name='x'),delete_cte_desk_lamp (id) as (delete from desk_lamp l1_1 where l1_1.id in (select id.id from id_cte id) returning id),delete_cte_lamp (id) as (delete from lamp l1_0 where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- Flows.deleteWhich [there, gone]
delete from mug m1_0 where m1_0.name=?
-- flush
-- Flows.emptyCart [there, gone]
insert into cart (name) values (?)
-- flush
-- Flows.emptyOrder [there, gone]
select nextval('orders_seq')
-- flush
insert into orders (name,id) values (?,?)
-- Flows.findAndRemove [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
select i1_0.cart_id,i1_0.id,i1_0.amount from cart_item i1_0 where i1_0.cart_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
select o1_0.item_id,o1_0.id,o1_0.text from cart_option o1_0 where o1_0.item_id=?
-- flush
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart_option where id=?
delete from cart_item where id=?
delete from cart where id=?
-- Flows.findAndRemove [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with IllegalArgumentException
-- Flows.findOrMake [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- Flows.findOrMake [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- Flows.forkWithId [there, gone]
select f1_0.id,f1_0.name from fork f1_0 where f1_0.id=?
-- flush
insert into fork (name,id) values (?,?)
-- Flows.itemForCart [there]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
insert into cart_item (amount,cart_id) values (?,?)
-- flush
-- Flows.itemForCart [gone]
select c1_0.id,c1_0.name from cart c1_0 where c1_0.id=?
-- fails with NoSuchElementException
-- Flows.mergeNew [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- Flows.nameLamps [there, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id),update_cte_lamp (id) as (update lamp dl1_1 set name='x' where dl1_1.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- Flows.nameUpperLamps [there, gone]
with id_cte (id) as materialized (select l1_0.id from lamp l1_0 left join desk_lamp l1_1 on l1_0.id=l1_1.id),update_cte_lamp (id) as (update lamp l1_0 set name='x' where l1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- Flows.neverStored [there, gone]
-- flush
-- Flows.newAndDeleted [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
delete from mug where id=?
-- Flows.newMug [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- Flows.newMugAndChange [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- Flows.newMugWithId [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
update mug set color=?,is_sold=?,maker_id=?,name=?,price=? where id=?
-- Flows.newMugWithId [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with OptimisticLockException
-- Flows.newMugs [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- Flows.parcelForNewAddress [there, gone]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- Flows.parcelForStoredAddress [there, gone]
insert into address (city) values (?)
insert into parcel (address_id,name) values (?,?)
-- flush
-- Flows.persistNew [there, gone]
insert into mug (color,is_sold,maker_id,name,price) values (?,?,?,?,?)
-- flush
-- Flows.personWithoutProfile [there, gone]
insert into person (name) values (?)
-- flush
-- Flows.raiseLamps [there, gone]
with id_cte (id) as materialized (select dl1_0.id from desk_lamp dl1_0 join lamp dl1_1 on dl1_0.id=dl1_1.id),update_cte_desk_lamp (id) as (update desk_lamp dl1_0 set height=1 where dl1_0.id in (select id.id from id_cte id) returning id) select count(*) from id_cte id
-- fails with SQLGrammarException
-- Flows.removeReference [there]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- flush
delete from mug where id=?
-- Flows.removeReference [gone]
select m1_0.id,m1_0.color,m1_0.is_sold,m1_0.maker_id,m1_0.name,m1_0.price from mug m1_0 where m1_0.id=?
-- fails with EntityNotFoundException
-- Flows.spoonWithId [there, gone]
-- flush
insert into spoon (name,version,id) values (?,?,?)
