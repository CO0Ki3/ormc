-- PlainKind.countByGiftForId
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=?
-- PlainKind.countByGiftForName
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- PlainKind.countDistinct
select count(distinct p1_0.gift_for_id) from purchase p1_0
-- PlainKind.countJoined
select count(distinct gf1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.countOfIt
select count(p1_0.gift_for_id) from purchase p1_0
-- PlainKind.countOfJoin
select count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.deleteByGiftForName
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- PlainKind.existsByGiftForName
select p1_0.id from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null fetch first ? rows only
select p1_0.id from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? fetch first ? rows only
-- PlainKind.fetch
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.fetchDistinct
select distinct p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.fetchLeft
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.fetchLimit
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by p1_0.id fetch first 5 rows only
-- PlainKind.fetchOrder
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name,gf1_0.id
-- PlainKind.fetchPage
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id fetch first ? rows only
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id offset ? rows fetch first ? rows only
-- PlainKind.fetchPageAndTotal
select count(p1_0.id) from purchase p1_0
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id fetch first ? rows only
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id offset ? rows fetch first ? rows only
-- PlainKind.fetchWhere
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x'
-- PlainKind.fetchWhereId
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=1
-- PlainKind.fetchedAndPath
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x' and gf1_0.id is not null
-- PlainKind.fetchedAndPathId
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=1 order by gf1_0.name
-- PlainKind.findByGiftFor
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=?
-- PlainKind.findByGiftForId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=?
-- PlainKind.findByGiftForIdAndGiftForName
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=? and gf1_0.name is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=? and gf1_0.name=?
-- PlainKind.findByGiftForIn
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id in (?)
-- PlainKind.findByGiftForIsNotNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is not null
-- PlainKind.findByGiftForIsNotNullAndGiftForName
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is not null and gf1_0.name is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is not null and gf1_0.name=?
-- PlainKind.findByGiftForIsNotNullOrderByGiftForNameAsc
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is not null order by gf1_0.name
-- PlainKind.findByGiftForIsNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is null
-- PlainKind.findByGiftForName
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- PlainKind.findByGiftForNameAndGiftForIsNotNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null and p1_0.gift_for_id is not null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? and p1_0.gift_for_id is not null
-- PlainKind.findByGiftForNameIsNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
-- PlainKind.findByGiftForNameOrId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null or p1_0.id=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? or p1_0.id=?
-- PlainKind.findByGiftForNameOrderByGiftForNameAsc
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null order by gf1_0.name
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.name
-- PlainKind.findByGiftForOrderByGiftForNameAsc
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is null order by gf1_0.name
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id=? order by gf1_0.name
-- PlainKind.findByOrderByGiftForIdAsc
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.id
-- PlainKind.findByOrderByGiftForNameAsc
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name
-- PlainKind.findGraphByIdGreaterThan
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id>?
-- PlainKind.findGraphPageByIdGreaterThan
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id>?
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id>? fetch first ? rows only
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id>? offset ? rows fetch first ? rows only
-- PlainKind.findPageByGiftForName
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
select count(p1_0.id) from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null fetch first ? rows only
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name is null offset ? rows fetch first ? rows only
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? fetch first ? rows only
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? offset ? rows fetch first ? rows only
-- PlainKind.findTop3ByIdGreaterThan
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.id>? fetch first ? rows only
-- PlainKind.groupById
select p1_0.gift_for_id,count(p1_0.id) from purchase p1_0 group by p1_0.gift_for_id
-- PlainKind.groupByIdOnly
select count(p1_0.id) from purchase p1_0 group by p1_0.gift_for_id order by p1_0.gift_for_id
-- PlainKind.groupByIt
select gf1_0.id,gf1_0.city_id,gf1_0.name,count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id group by gf1_0.id
-- PlainKind.groupByItAndOrderById
select gf1_0.id,gf1_0.city_id,gf1_0.name,count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x' group by gf1_0.id order by count(p1_0.id) desc,p1_0.gift_for_id desc
-- PlainKind.groupByJoined
select gf1_0.id,gf1_0.city_id,gf1_0.name,count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id group by gf1_0.id order by gf1_0.id
-- PlainKind.groupByProperty
select gf1_0.name,count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id group by gf1_0.name
-- PlainKind.isNotNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is not null
-- PlainKind.isNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is null
-- PlainKind.joined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x'
-- PlainKind.joinedAndIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is not null and gf1_0.name='x'
-- PlainKind.joinedAndPath
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x' order by gf1_0.name
-- PlainKind.joinedBoth
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=1 and gf1_0.name='x' order by gf1_0.id
-- PlainKind.joinedId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is null
-- PlainKind.joinedIdOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.id
-- PlainKind.joinedIsNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is null
-- PlainKind.joinedIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is null
-- PlainKind.joinedOn
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id and gf1_0.name='x' where gf1_0.id is not null
-- PlainKind.joinedOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name
-- PlainKind.joinedPage
select count(p1_0.id) from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id fetch first ? rows only
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id offset ? rows fetch first ? rows only
-- PlainKind.orderById
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 order by p1_0.gift_for_id
-- PlainKind.orderByIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 order by p1_0.gift_for_id
-- PlainKind.orderByProperty
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name
-- PlainKind.select
select gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.selectAndOrderById
select gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id>1 order by p1_0.gift_for_id
-- PlainKind.selectBoth
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.selectId
select p1_0.gift_for_id from purchase p1_0
-- PlainKind.selectJoined
select gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.selectJoinedBoth
select gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.selectJoinedId
select gf1_0.id from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.selectProperty
select gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- PlainKind.subquery
select b1_0.id,b1_0.city_id,b1_0.name from buyer b1_0 where b1_0.id in (select p1_0.gift_for_id from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x')
-- PlainKind.where
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name='x'
-- PlainKind.whereAmong
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id in (?)
-- PlainKind.whereId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=1
-- PlainKind.whereSame
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=?
-- RequiredKind.countByPurchaseId
select count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=?
-- RequiredKind.countByPurchaseTotal
select count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- RequiredKind.countDistinct
select count(distinct r1_0.purchase_id) from refund r1_0
-- RequiredKind.countJoined
select count(distinct p1_0.id) from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.countOfIt
select count(r1_0.purchase_id) from refund r1_0
-- RequiredKind.countOfJoin
select count(r1_0.id) from refund r1_0
-- RequiredKind.deleteByPurchaseTotal
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- RequiredKind.existsByPurchaseTotal
select r1_0.id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? fetch first ? rows only
-- RequiredKind.fetch
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.fetchDistinct
select distinct r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.fetchLeft
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.fetchLimit
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by r1_0.id fetch first 5 rows only
-- RequiredKind.fetchOrder
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total,p1_0.id
-- RequiredKind.fetchPage
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id fetch first ? rows only
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id offset ? rows fetch first ? rows only
-- RequiredKind.fetchPageAndTotal
select count(r1_0.id) from refund r1_0
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id fetch first ? rows only
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id offset ? rows fetch first ? rows only
-- RequiredKind.fetchWhere
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1
-- RequiredKind.fetchWhereId
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=1
-- RequiredKind.fetchedAndPath
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1 and p1_0.id is not null
-- RequiredKind.fetchedAndPathId
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=1 order by p1_0.total
-- RequiredKind.findByOrderByPurchaseIdAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.id
-- RequiredKind.findByOrderByPurchaseTotalAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total
-- RequiredKind.findByPurchase
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=?
-- RequiredKind.findByPurchaseId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=?
-- RequiredKind.findByPurchaseIdAndPurchaseTotal
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=? and p1_0.total=?
-- RequiredKind.findByPurchaseIn
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id in (?)
-- RequiredKind.findByPurchaseIsNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is not null
-- RequiredKind.findByPurchaseIsNotNullAndPurchaseTotal
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is not null and p1_0.total=?
-- RequiredKind.findByPurchaseIsNotNullOrderByPurchaseTotalAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is not null order by p1_0.total
-- RequiredKind.findByPurchaseIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is null
-- RequiredKind.findByPurchaseOrderByPurchaseTotalAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is null order by p1_0.total
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=? order by p1_0.total
-- RequiredKind.findByPurchaseTotal
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- RequiredKind.findByPurchaseTotalAndPurchaseIsNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? and p1_0.id is not null
-- RequiredKind.findByPurchaseTotalIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total is null
-- RequiredKind.findByPurchaseTotalOrId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? or r1_0.id=?
-- RequiredKind.findByPurchaseTotalOrderByPurchaseTotalAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.total
-- RequiredKind.findGraphByIdGreaterThan
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id>?
-- RequiredKind.findGraphPageByIdGreaterThan
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id>?
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id>? fetch first ? rows only
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id>? offset ? rows fetch first ? rows only
-- RequiredKind.findPageByPurchaseTotal
select count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? offset ? rows fetch first ? rows only
-- RequiredKind.findTop3ByIdGreaterThan
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.id>? fetch first ? rows only
-- RequiredKind.groupById
select r1_0.purchase_id,count(r1_0.id) from refund r1_0 group by r1_0.purchase_id
-- RequiredKind.groupByIdOnly
select count(r1_0.id) from refund r1_0 group by r1_0.purchase_id order by r1_0.purchase_id
-- RequiredKind.groupByIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id group by p1_0.id
-- RequiredKind.groupByItAndOrderById
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1 group by p1_0.id order by count(r1_0.id) desc,r1_0.purchase_id desc
-- RequiredKind.groupByJoined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id group by p1_0.id order by p1_0.id
-- RequiredKind.groupByProperty
select p1_0.total,count(r1_0.id) from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id group by p1_0.total
-- RequiredKind.isNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is not null
-- RequiredKind.isNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is null
-- RequiredKind.joined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1
-- RequiredKind.joinedAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is not null and p1_0.total=1
-- RequiredKind.joinedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1 order by p1_0.total
-- RequiredKind.joinedBoth
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=1 and p1_0.total=1 order by p1_0.id
-- RequiredKind.joinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is null
-- RequiredKind.joinedIdOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.id
-- RequiredKind.joinedIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is null
-- RequiredKind.joinedIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is null
-- RequiredKind.joinedOn
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id and p1_0.total=1 where p1_0.id is not null
-- RequiredKind.joinedOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total
-- RequiredKind.joinedPage
select count(r1_0.id) from refund r1_0
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 offset ? rows fetch first ? rows only
-- RequiredKind.orderById
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 order by r1_0.purchase_id
-- RequiredKind.orderByIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 order by r1_0.purchase_id
-- RequiredKind.orderByProperty
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total
-- RequiredKind.select
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.selectAndOrderById
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.purchase_id>1 order by r1_0.purchase_id
-- RequiredKind.selectBoth
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.selectId
select r1_0.purchase_id from refund r1_0
-- RequiredKind.selectJoined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.selectJoinedBoth
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.selectJoinedId
select p1_0.id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.selectProperty
select p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- RequiredKind.subquery
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.id in (select r1_0.purchase_id from refund r1_0 join purchase p2_0 on p2_0.id=r1_0.purchase_id where p2_0.total=1)
-- RequiredKind.where
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=1
-- RequiredKind.whereAmong
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id in (?)
-- RequiredKind.whereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=1
-- RequiredKind.whereSame
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=?
-- RequiredKeyKind.countByRegionId
select count(r1_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=?
-- RequiredKeyKind.countByRegionName
select count(r1_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
select count(r1_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- RequiredKeyKind.countDistinct
select count(distinct r1_0.made_in) from refund r1_0
-- RequiredKeyKind.countJoined
select count(distinct r2_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.countOfIt
select count(r1_0.made_in) from refund r1_0
-- RequiredKeyKind.countOfJoin
select count(r1_0.id) from refund r1_0
-- RequiredKeyKind.deleteByRegionName
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- RequiredKeyKind.existsByRegionName
select r1_0.id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null fetch first ? rows only
select r1_0.id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? fetch first ? rows only
-- RequiredKeyKind.fetch
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.fetchDistinct
select distinct r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.fetchLeft
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.fetchLimit
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in order by r1_0.id fetch first 5 rows only
-- RequiredKeyKind.fetchOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name,r2_0.id
-- RequiredKeyKind.fetchPage
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in offset ? rows fetch first ? rows only
-- RequiredKeyKind.fetchPageAndTotal
select count(r1_0.id) from refund r1_0
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in offset ? rows fetch first ? rows only
-- RequiredKeyKind.fetchWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x'
-- RequiredKeyKind.fetchWhereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=1
-- RequiredKeyKind.fetchedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x' and r2_0.id is not null
-- RequiredKeyKind.fetchedAndPathId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=1 order by r2_0.name
-- RequiredKeyKind.findByOrderByRegionIdAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.id
-- RequiredKeyKind.findByOrderByRegionNameAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name
-- RequiredKeyKind.findByRegion
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=?
-- RequiredKeyKind.findByRegionId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=?
-- RequiredKeyKind.findByRegionIdAndRegionName
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=? and r2_0.name is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=? and r2_0.name=?
-- RequiredKeyKind.findByRegionIn
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in in (?)
-- RequiredKeyKind.findByRegionIsNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is not null
-- RequiredKeyKind.findByRegionIsNotNullAndRegionName
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is not null and r2_0.name is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is not null and r2_0.name=?
-- RequiredKeyKind.findByRegionIsNotNullOrderByRegionNameAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is not null order by r2_0.name
-- RequiredKeyKind.findByRegionIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is null
-- RequiredKeyKind.findByRegionName
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- RequiredKeyKind.findByRegionNameAndRegionIsNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null and r1_0.made_in is not null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? and r1_0.made_in is not null
-- RequiredKeyKind.findByRegionNameIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
-- RequiredKeyKind.findByRegionNameOrId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null or r1_0.id=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? or r1_0.id=?
-- RequiredKeyKind.findByRegionNameOrderByRegionNameAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null order by r2_0.name
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.name
-- RequiredKeyKind.findByRegionOrderByRegionNameAsc
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is null order by r2_0.name
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in=? order by r2_0.name
-- RequiredKeyKind.findGraphByIdGreaterThan
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id>?
-- RequiredKeyKind.findGraphPageByIdGreaterThan
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id>?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id>? fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id>? offset ? rows fetch first ? rows only
-- RequiredKeyKind.findPageByRegionName
select count(r1_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
select count(r1_0.id) from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name is null offset ? rows fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? offset ? rows fetch first ? rows only
-- RequiredKeyKind.findTop3ByIdGreaterThan
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.id>? fetch first ? rows only
-- RequiredKeyKind.groupById
select r1_0.made_in,count(r1_0.id) from refund r1_0 group by r1_0.made_in
-- RequiredKeyKind.groupByIdOnly
select count(r1_0.id) from refund r1_0 group by r1_0.made_in order by r1_0.made_in
-- RequiredKeyKind.groupByIt
select r2_0.id,r2_0.name,count(r1_0.id) from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in group by r2_0.id
-- RequiredKeyKind.groupByItAndOrderById
select r2_0.id,r2_0.name,count(r1_0.id) from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x' group by r2_0.id order by count(r1_0.id) desc,r1_0.made_in desc
-- RequiredKeyKind.groupByJoined
select r2_0.id,r2_0.name,count(r1_0.id) from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in group by r2_0.id order by r2_0.id
-- RequiredKeyKind.groupByProperty
select r2_0.name,count(r1_0.id) from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in group by r2_0.name
-- RequiredKeyKind.isNotNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is not null
-- RequiredKeyKind.isNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is null
-- RequiredKeyKind.joined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x'
-- RequiredKeyKind.joinedAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is not null and r2_0.name='x'
-- RequiredKeyKind.joinedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x' order by r2_0.name
-- RequiredKeyKind.joinedBoth
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=1 and r2_0.name='x' order by r2_0.id
-- RequiredKeyKind.joinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is null
-- RequiredKeyKind.joinedIdOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.id
-- RequiredKeyKind.joinedIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is null
-- RequiredKeyKind.joinedIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is null
-- RequiredKeyKind.joinedOn
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in and r2_0.name='x' where r2_0.id is not null
-- RequiredKeyKind.joinedOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name
-- RequiredKeyKind.joinedPage
select count(r1_0.id) from refund r1_0
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 fetch first ? rows only
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 offset ? rows fetch first ? rows only
-- RequiredKeyKind.orderById
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 order by r1_0.made_in
-- RequiredKeyKind.orderByIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 order by r1_0.made_in
-- RequiredKeyKind.orderByProperty
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name
-- RequiredKeyKind.select
select r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.selectAndOrderById
select r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in>1 order by r1_0.made_in
-- RequiredKeyKind.selectBoth
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id,r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.selectId
select r1_0.made_in from refund r1_0
-- RequiredKeyKind.selectJoined
select r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.selectJoinedBoth
select r2_0.id,r2_0.name,r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.selectJoinedId
select r2_0.id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.selectProperty
select r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- RequiredKeyKind.subquery
select r1_0.id,r1_0.name from region r1_0 where r1_0.id in (select r2_0.made_in from refund r2_0 join region r3_0 on r3_0.id=r2_0.made_in where r3_0.name='x')
-- RequiredKeyKind.where
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name='x'
-- RequiredKeyKind.whereAmong
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in in (?)
-- RequiredKeyKind.whereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=1
-- RequiredKeyKind.whereSame
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=?
-- OtherColumnKind.countByCodedId
select count(s1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=?
-- OtherColumnKind.countByCodedName
select count(s1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
select count(s1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- OtherColumnKind.countDistinct
select count(distinct s1_0.coded) from scan s1_0
-- OtherColumnKind.countJoined
select count(distinct c1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.countOfIt
select count(s1_0.coded) from scan s1_0
-- OtherColumnKind.countOfJoin
select count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.deleteByCodedName
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- OtherColumnKind.existsByCodedName
select s1_0.id from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null fetch first ? rows only
select s1_0.id from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? fetch first ? rows only
-- OtherColumnKind.fetch
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.fetchDistinct
select distinct s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.fetchLeft
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.fetchLimit
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by s1_0.id fetch first 5 rows only
-- OtherColumnKind.fetchOrder
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name,c1_0.id
-- OtherColumnKind.fetchPage
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded fetch first ? rows only
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded offset ? rows fetch first ? rows only
-- OtherColumnKind.fetchPageAndTotal
select count(s1_0.id) from scan s1_0
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded fetch first ? rows only
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded offset ? rows fetch first ? rows only
-- OtherColumnKind.fetchWhere
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x'
-- OtherColumnKind.fetchWhereId
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=1
-- OtherColumnKind.fetchWhereKey
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.code='x'
-- OtherColumnKind.fetchedAndPath
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x' and c1_0.id is not null
-- OtherColumnKind.fetchedAndPathId
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=1 order by c1_0.name
-- OtherColumnKind.findByCoded
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded=?
-- OtherColumnKind.findByCodedCode
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.code is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.code=?
-- OtherColumnKind.findByCodedId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=?
-- OtherColumnKind.findByCodedIdAndCodedName
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=? and c1_0.name is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=? and c1_0.name=?
-- OtherColumnKind.findByCodedIn
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded in (?)
-- OtherColumnKind.findByCodedIsNotNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is not null
-- OtherColumnKind.findByCodedIsNotNullAndCodedName
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is not null and c1_0.name is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is not null and c1_0.name=?
-- OtherColumnKind.findByCodedIsNotNullOrderByCodedNameAsc
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is not null order by c1_0.name
-- OtherColumnKind.findByCodedIsNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is null
-- OtherColumnKind.findByCodedName
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- OtherColumnKind.findByCodedNameAndCodedIsNotNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null and s1_0.coded is not null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? and s1_0.coded is not null
-- OtherColumnKind.findByCodedNameIsNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
-- OtherColumnKind.findByCodedNameOrId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null or s1_0.id=?
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? or s1_0.id=?
-- OtherColumnKind.findByCodedNameOrderByCodedNameAsc
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null order by c1_0.name
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.name
-- OtherColumnKind.findByCodedOrderByCodedNameAsc
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is null order by c1_0.name
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded=? order by c1_0.name
-- OtherColumnKind.findByOrderByCodedIdAsc
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.id
-- OtherColumnKind.findByOrderByCodedNameAsc
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name
-- OtherColumnKind.findGraphByIdGreaterThan
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id>?
-- OtherColumnKind.findGraphPageByIdGreaterThan
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id>?
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id>? fetch first ? rows only
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id>? offset ? rows fetch first ? rows only
-- OtherColumnKind.findPageByCodedName
select count(s1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
select count(s1_0.id) from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null fetch first ? rows only
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name is null offset ? rows fetch first ? rows only
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? fetch first ? rows only
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? offset ? rows fetch first ? rows only
-- OtherColumnKind.findTop3ByIdGreaterThan
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.id>? fetch first ? rows only
-- OtherColumnKind.groupById
select c1_0.id,count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by c1_0.id
-- OtherColumnKind.groupByIdOnly
select count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by s1_0.coded order by c1_0.id
-- OtherColumnKind.groupByIt
select c1_0.id,c1_0.code,c1_0.name,count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by c1_0.id
-- OtherColumnKind.groupByItAndOrderById
select c1_0.id,c1_0.code,c1_0.name,count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x' group by c1_0.id order by count(s1_0.id) desc,c1_0.id desc
-- OtherColumnKind.groupByJoined
select c1_0.id,c1_0.code,c1_0.name,count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by c1_0.id order by c1_0.id
-- OtherColumnKind.groupByProperty
select c1_0.name,count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by c1_0.name
-- OtherColumnKind.isNotNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is not null
-- OtherColumnKind.isNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is null
-- OtherColumnKind.joined
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x'
-- OtherColumnKind.joinedAndIt
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id is not null and c1_0.name='x'
-- OtherColumnKind.joinedAndPath
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x' order by c1_0.name
-- OtherColumnKind.joinedBoth
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=1 and c1_0.name='x' order by c1_0.id
-- OtherColumnKind.joinedId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id is null
-- OtherColumnKind.joinedIdOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.id
-- OtherColumnKind.joinedIsNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id is null
-- OtherColumnKind.joinedIt
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id is null
-- OtherColumnKind.joinedOn
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded and c1_0.name='x' where c1_0.id is not null
-- OtherColumnKind.joinedOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name
-- OtherColumnKind.joinedPage
select count(s1_0.id) from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded fetch first ? rows only
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded offset ? rows fetch first ? rows only
-- OtherColumnKind.orderById
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.id
-- OtherColumnKind.orderByIt
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 order by s1_0.coded
-- OtherColumnKind.orderByKey
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 order by s1_0.coded
-- OtherColumnKind.orderByProperty
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name
-- OtherColumnKind.select
select c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectAndOrderById
select c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id>1 order by c1_0.id
-- OtherColumnKind.selectBoth
select s1_0.id,s1_0.coded,s1_0.later,c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectId
select c1_0.id from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectJoined
select c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectJoinedBoth
select c1_0.id,c1_0.code,c1_0.name,s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectJoinedId
select c1_0.id from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.selectKey
select s1_0.coded from scan s1_0
-- OtherColumnKind.selectProperty
select c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- OtherColumnKind.subquery
select c1_0.id,c1_0.code,c1_0.name from coded c1_0 where c1_0.id in (select c2_0.id from scan s1_0 join coded c2_0 on c2_0.code=s1_0.coded where c2_0.name='x')
-- OtherColumnKind.where
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name='x'
-- OtherColumnKind.whereAmong
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded in (?)
-- OtherColumnKind.whereId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=1
-- OtherColumnKind.whereKey
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded='x'
-- OtherColumnKind.whereSame
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded=?
-- EmbeddedKind.countByContactViaId
select count(b1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=?
-- EmbeddedKind.countByContactViaName
select count(b1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
select count(b1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=?
-- EmbeddedKind.countDistinct
select count(distinct b1_0.via_id) from branch b1_0
-- EmbeddedKind.countJoined
select count(distinct v1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.countOfIt
select count(b1_0.via_id) from branch b1_0
-- EmbeddedKind.countOfJoin
select count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.deleteByContactViaName
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=?
-- EmbeddedKind.existsByContactViaName
select b1_0.id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null fetch first ? rows only
select b1_0.id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? fetch first ? rows only
-- EmbeddedKind.fetch
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.fetchDistinct
select distinct b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.fetchLeft
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.fetchLimit
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id order by b1_0.id fetch first 5 rows only
-- EmbeddedKind.fetchOrder
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name,v1_0.id
-- EmbeddedKind.fetchPage
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id fetch first ? rows only
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id offset ? rows fetch first ? rows only
-- EmbeddedKind.fetchPageAndTotal
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id fetch first ? rows only
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id offset ? rows fetch first ? rows only
select count(b1_0.id) from branch b1_0
-- EmbeddedKind.fetchWhere
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x'
-- EmbeddedKind.fetchWhereId
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=1
-- EmbeddedKind.fetchedAndPath
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x' and v1_0.id is not null
-- EmbeddedKind.fetchedAndPathId
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=1 order by v1_0.name
-- EmbeddedKind.findByContactVia
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=?
-- EmbeddedKind.findByContactViaId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=?
-- EmbeddedKind.findByContactViaIdAndContactViaName
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=? and v1_0.name is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=? and v1_0.name=?
-- EmbeddedKind.findByContactViaIn
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id in (?)
-- EmbeddedKind.findByContactViaIsNotNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is not null
-- EmbeddedKind.findByContactViaIsNotNullAndContactViaName
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id is not null and v1_0.name is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id is not null and v1_0.name=?
-- EmbeddedKind.findByContactViaIsNotNullOrderByContactViaNameAsc
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id is not null order by v1_0.name
-- EmbeddedKind.findByContactViaIsNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is null
-- EmbeddedKind.findByContactViaName
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=?
-- EmbeddedKind.findByContactViaNameAndContactViaIsNotNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null and b1_0.via_id is not null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? and b1_0.via_id is not null
-- EmbeddedKind.findByContactViaNameIsNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
-- EmbeddedKind.findByContactViaNameOrId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null or b1_0.id=?
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? or b1_0.id=?
-- EmbeddedKind.findByContactViaNameOrderByContactViaNameAsc
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null order by v1_0.name
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? order by v1_0.name
-- EmbeddedKind.findByContactViaOrderByContactViaNameAsc
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id is null order by v1_0.name
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id=? order by v1_0.name
-- EmbeddedKind.findByOrderByContactViaIdAsc
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.id
-- EmbeddedKind.findByOrderByContactViaNameAsc
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name
-- EmbeddedKind.findPageByContactViaName
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null fetch first ? rows only
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null offset ? rows fetch first ? rows only
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=?
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? fetch first ? rows only
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? offset ? rows fetch first ? rows only
select count(b1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name is null
select count(b1_0.id) from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=?
-- EmbeddedKind.groupById
select b1_0.via_id,count(b1_0.id) from branch b1_0 group by b1_0.via_id
-- EmbeddedKind.groupByIdOnly
select count(b1_0.id) from branch b1_0 group by b1_0.via_id order by b1_0.via_id
-- EmbeddedKind.groupByIt
select v1_0.id,v1_0.name,count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id group by v1_0.id
-- EmbeddedKind.groupByItAndOrderById
select v1_0.id,v1_0.name,count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x' group by v1_0.id order by count(b1_0.id) desc,b1_0.via_id desc
-- EmbeddedKind.groupByJoined
select v1_0.id,v1_0.name,count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id group by v1_0.id order by v1_0.id
-- EmbeddedKind.groupByProperty
select v1_0.name,count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id group by v1_0.name
-- EmbeddedKind.isNotNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is not null
-- EmbeddedKind.isNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is null
-- EmbeddedKind.joined
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x'
-- EmbeddedKind.joinedAndIt
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id is not null and v1_0.name='x'
-- EmbeddedKind.joinedAndPath
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x' order by v1_0.name
-- EmbeddedKind.joinedBoth
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=1 and v1_0.name='x' order by v1_0.id
-- EmbeddedKind.joinedId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id is null
-- EmbeddedKind.joinedIdOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.id
-- EmbeddedKind.joinedIsNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id is null
-- EmbeddedKind.joinedIt
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id is null
-- EmbeddedKind.joinedOn
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id and v1_0.name='x' where v1_0.id is not null
-- EmbeddedKind.joinedOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name
-- EmbeddedKind.joinedPage
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id fetch first ? rows only
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id offset ? rows fetch first ? rows only
select count(b1_0.id) from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.orderById
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 order by b1_0.via_id
-- EmbeddedKind.orderByIt
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 order by b1_0.via_id
-- EmbeddedKind.orderByProperty
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id order by v2_0.name
-- EmbeddedKind.select
select v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.selectAndOrderById
select v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where b1_0.via_id>1 order by b1_0.via_id
-- EmbeddedKind.selectBoth
select b1_0.id,b1_0.phone,b1_0.via_id,v2_0.id,v2_0.name from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id
-- EmbeddedKind.selectId
select b1_0.via_id from branch b1_0
-- EmbeddedKind.selectJoined
select v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.selectJoinedBoth
select v1_0.id,v1_0.name,b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.selectJoinedId
select v1_0.id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.selectProperty
select v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- EmbeddedKind.subquery
select m1_0.id,m1_0.name from maker m1_0 where m1_0.id in (select b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name='x')
-- EmbeddedKind.where
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id where v2_0.name='x'
-- EmbeddedKind.whereAmong
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id in (?)
-- EmbeddedKind.whereId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=1
-- EmbeddedKind.whereSame
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=?
-- OtherSideKind.countByCardId
select count(m1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- OtherSideKind.countByCardNumber
select count(m1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
select count(m1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- OtherSideKind.countDistinct
select count(distinct c1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.countJoined
select count(distinct c1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.countOfIt
select count(c1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.countOfJoin
select count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.deleteByCardNumber
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- OtherSideKind.existsByCardNumber
select m1_0.id from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null fetch first ? rows only
select m1_0.id from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? fetch first ? rows only
-- OtherSideKind.fetch
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.fetchDistinct
select distinct m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.fetchLeft
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.fetchLimit
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by m1_0.id fetch first 5 rows only
-- OtherSideKind.fetchOrder
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number,c1_0.id
-- OtherSideKind.fetchPage
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id fetch first ? rows only
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id offset ? rows fetch first ? rows only
-- OtherSideKind.fetchPageAndTotal
select count(m1_0.id) from member m1_0
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id fetch first ? rows only
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id offset ? rows fetch first ? rows only
-- OtherSideKind.fetchWhere
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x'
-- OtherSideKind.fetchWhereId
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=1
-- OtherSideKind.fetchedAndPath
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x' and c1_0.id is not null
-- OtherSideKind.fetchedAndPathId
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=1 order by c1_0.number
-- OtherSideKind.findByCard
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- OtherSideKind.findByCardId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- OtherSideKind.findByCardIdAndCardNumber
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? and c1_0.number is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? and c1_0.number=?
-- OtherSideKind.findByCardIn
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id in (?)
-- OtherSideKind.findByCardIsNotNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null
-- OtherSideKind.findByCardIsNotNullAndCardNumber
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null and c1_0.number is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null and c1_0.number=?
-- OtherSideKind.findByCardIsNotNullOrderByCardNumberAsc
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null order by c1_0.number
-- OtherSideKind.findByCardIsNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- OtherSideKind.findByCardNumber
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- OtherSideKind.findByCardNumberAndCardIsNotNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null and c1_0.id is not null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? and c1_0.id is not null
-- OtherSideKind.findByCardNumberIsNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
-- OtherSideKind.findByCardNumberOrId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null or m1_0.id=?
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? or m1_0.id=?
-- OtherSideKind.findByCardNumberOrderByCardNumberAsc
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null order by c1_0.number
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- OtherSideKind.findByCardOrderByCardNumberAsc
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null order by c1_0.number
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? order by c1_0.number
-- OtherSideKind.findByOrderByCardIdAsc
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.id
-- OtherSideKind.findByOrderByCardNumberAsc
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number
-- OtherSideKind.findGraphByIdGreaterThan
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id>?
-- OtherSideKind.findGraphPageByIdGreaterThan
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id>?
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id>? fetch first ? rows only
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id>? offset ? rows fetch first ? rows only
-- OtherSideKind.findPageByCardNumber
select count(m1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
select count(m1_0.id) from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null fetch first ? rows only
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number is null offset ? rows fetch first ? rows only
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? fetch first ? rows only
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? offset ? rows fetch first ? rows only
-- OtherSideKind.findTop3ByIdGreaterThan
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where m1_0.id>? fetch first ? rows only
-- OtherSideKind.groupById
select c1_0.id,count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.id
-- OtherSideKind.groupByIdOnly
select count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.id order by c1_0.id
-- OtherSideKind.groupByIt
select c1_0.id,m1_0.id,m1_0.name,c1_0.number,count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.id
-- OtherSideKind.groupByItAndOrderById
select c1_0.id,m1_0.id,m1_0.name,c1_0.number,count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x' group by c1_0.id order by count(m1_0.id) desc,c1_0.id desc
-- OtherSideKind.groupByJoined
select c1_0.id,m1_0.id,m1_0.name,c1_0.number,count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.id order by c1_0.id
-- OtherSideKind.groupByProperty
select c1_0.number,count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.number
-- OtherSideKind.isNotNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null
-- OtherSideKind.isNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- OtherSideKind.joined
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x'
-- OtherSideKind.joinedAndIt
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null and c1_0.number='x'
-- OtherSideKind.joinedAndPath
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x' order by c1_0.number
-- OtherSideKind.joinedBoth
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=1 and c1_0.number='x' order by c1_0.id
-- OtherSideKind.joinedId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- OtherSideKind.joinedIdOrder
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.id
-- OtherSideKind.joinedIsNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- OtherSideKind.joinedIt
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- OtherSideKind.joinedOn
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id and c1_0.number='x' where c1_0.id is not null
-- OtherSideKind.joinedOrder
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number
-- OtherSideKind.joinedPage
select count(m1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id fetch first ? rows only
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id offset ? rows fetch first ? rows only
-- OtherSideKind.orderById
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.id
-- OtherSideKind.orderByIt
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.id
-- OtherSideKind.orderByProperty
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number
-- OtherSideKind.select
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectAndOrderById
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id>1 order by c1_0.id
-- OtherSideKind.selectBoth
select m1_0.id,m1_0.name,c1_0.id,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectId
select c1_0.id from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectJoined
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectJoinedBoth
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectJoinedId
select c1_0.id from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.selectProperty
select c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- OtherSideKind.subquery
select c1_0.id,c1_0.member_id,c1_0.number from card c1_0 where c1_0.id in (select c2_0.id from member m2_0 join card c2_0 on m2_0.id=c2_0.member_id where c2_0.number='x')
-- OtherSideKind.where
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number='x'
-- OtherSideKind.whereAmong
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id in (?)
-- OtherSideKind.whereId
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=1
-- OtherSideKind.whereSame
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- RequiredOtherSideKind.countBySafeKeyId
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- RequiredOtherSideKind.countBySafeKeyShape
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- RequiredOtherSideKind.countDistinct
select count(distinct sk1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.countJoined
select count(distinct sk1_0.id) from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.countOfIt
select count(sk1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.countOfJoin
select count(s1_0.id) from safe s1_0
-- RequiredOtherSideKind.deleteBySafeKeyShape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- RequiredOtherSideKind.existsBySafeKeyShape
select s1_0.id from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null fetch first ? rows only
select s1_0.id from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? fetch first ? rows only
-- RequiredOtherSideKind.fetch
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.fetchDistinct
select distinct s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.fetchLeft
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.fetchLimit
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by s1_0.id fetch first 5 rows only
-- RequiredOtherSideKind.fetchOrder
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape,sk1_0.id
-- RequiredOtherSideKind.fetchPage
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id fetch first ? rows only
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id offset ? rows fetch first ? rows only
-- RequiredOtherSideKind.fetchPageAndTotal
select count(s1_0.id) from safe s1_0
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id fetch first ? rows only
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id offset ? rows fetch first ? rows only
-- RequiredOtherSideKind.fetchWhere
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x'
-- RequiredOtherSideKind.fetchWhereId
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=1
-- RequiredOtherSideKind.fetchedAndPath
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x' and sk1_0.id is not null
-- RequiredOtherSideKind.fetchedAndPathId
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=1 order by sk1_0.shape
-- RequiredOtherSideKind.findByOrderBySafeKeyIdAsc
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.id
-- RequiredOtherSideKind.findByOrderBySafeKeyShapeAsc
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape
-- RequiredOtherSideKind.findBySafeKey
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.findBySafeKeyId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- RequiredOtherSideKind.findBySafeKeyIdAndSafeKeyShape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? and sk1_0.shape is null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? and sk1_0.shape=?
-- RequiredOtherSideKind.findBySafeKeyIn
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id in (?)
-- RequiredOtherSideKind.findBySafeKeyIsNotNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null
-- RequiredOtherSideKind.findBySafeKeyIsNotNullAndSafeKeyShape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null and sk1_0.shape is null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null and sk1_0.shape=?
-- RequiredOtherSideKind.findBySafeKeyIsNotNullOrderBySafeKeyShapeAsc
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null order by sk1_0.shape
-- RequiredOtherSideKind.findBySafeKeyIsNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.findBySafeKeyOrderBySafeKeyShapeAsc
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null order by sk1_0.shape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? order by sk1_0.shape
-- RequiredOtherSideKind.findBySafeKeyShape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- RequiredOtherSideKind.findBySafeKeyShapeAndSafeKeyIsNotNull
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null and sk1_0.id is not null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? and sk1_0.id is not null
-- RequiredOtherSideKind.findBySafeKeyShapeIsNull
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
-- RequiredOtherSideKind.findBySafeKeyShapeOrId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null or s1_0.id=?
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? or s1_0.id=?
-- RequiredOtherSideKind.findBySafeKeyShapeOrderBySafeKeyShapeAsc
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null order by sk1_0.shape
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- RequiredOtherSideKind.findGraphByIdGreaterThan
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id>?
-- RequiredOtherSideKind.findGraphPageByIdGreaterThan
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id>?
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id>? fetch first ? rows only
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id>? offset ? rows fetch first ? rows only
-- RequiredOtherSideKind.findPageBySafeKeyShape
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null fetch first ? rows only
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape is null offset ? rows fetch first ? rows only
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? fetch first ? rows only
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? offset ? rows fetch first ? rows only
-- RequiredOtherSideKind.findTop3ByIdGreaterThan
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where s1_0.id>? fetch first ? rows only
-- RequiredOtherSideKind.groupById
select sk1_0.id,count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.id
-- RequiredOtherSideKind.groupByIdOnly
select count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.id order by sk1_0.id
-- RequiredOtherSideKind.groupByIt
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape,count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.id
-- RequiredOtherSideKind.groupByItAndOrderById
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape,count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x' group by sk1_0.id order by count(s1_0.id) desc,sk1_0.id desc
-- RequiredOtherSideKind.groupByJoined
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape,count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.id order by sk1_0.id
-- RequiredOtherSideKind.groupByProperty
select sk1_0.shape,count(s1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.shape
-- RequiredOtherSideKind.isNotNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null
-- RequiredOtherSideKind.isNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.joined
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x'
-- RequiredOtherSideKind.joinedAndIt
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null and sk1_0.shape='x'
-- RequiredOtherSideKind.joinedAndPath
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x' order by sk1_0.shape
-- RequiredOtherSideKind.joinedBoth
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=1 and sk1_0.shape='x' order by sk1_0.id
-- RequiredOtherSideKind.joinedId
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.joinedIdOrder
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.id
-- RequiredOtherSideKind.joinedIsNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.joinedIt
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- RequiredOtherSideKind.joinedOn
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id and sk1_0.shape='x' where sk1_0.id is not null
-- RequiredOtherSideKind.joinedOrder
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape
-- RequiredOtherSideKind.joinedPage
select count(s1_0.id) from safe s1_0
select s1_0.id,s1_0.name from safe s1_0
select s1_0.id,s1_0.name from safe s1_0 fetch first ? rows only
select s1_0.id,s1_0.name from safe s1_0 offset ? rows fetch first ? rows only
-- RequiredOtherSideKind.orderById
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.id
-- RequiredOtherSideKind.orderByIt
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.id
-- RequiredOtherSideKind.orderByProperty
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape
-- RequiredOtherSideKind.select
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectAndOrderById
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id>1 order by sk1_0.id
-- RequiredOtherSideKind.selectBoth
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectId
select sk1_0.id from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectJoined
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectJoinedBoth
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectJoinedId
select sk1_0.id from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.selectProperty
select sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- RequiredOtherSideKind.subquery
select sk1_0.id,sk1_0.safe_id,sk1_0.shape from safe_key sk1_0 where sk1_0.id in (select sk2_0.id from safe s2_0 join safe_key sk2_0 on s2_0.id=sk2_0.safe_id where sk2_0.shape='x')
-- RequiredOtherSideKind.where
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape='x'
-- RequiredOtherSideKind.whereAmong
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id in (?)
-- RequiredOtherSideKind.whereId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=1
-- RequiredOtherSideKind.whereSame
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- SameKeyKind.countByLetterId
select count(i1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- SameKeyKind.countByLetterText
select count(i1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
select count(i1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- SameKeyKind.countDistinct
select count(distinct l1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.countJoined
select count(distinct l1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.countOfIt
select count(l1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.countOfJoin
select count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.deleteByLetterText
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- SameKeyKind.existsByLetterText
select i1_0.id from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null fetch first ? rows only
select i1_0.id from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? fetch first ? rows only
-- SameKeyKind.fetch
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.fetchDistinct
select distinct i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.fetchLeft
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.fetchLimit
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by i1_0.id fetch first 5 rows only
-- SameKeyKind.fetchOrder
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text,l1_0.id
-- SameKeyKind.fetchPage
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id fetch first ? rows only
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id offset ? rows fetch first ? rows only
-- SameKeyKind.fetchPageAndTotal
select count(i1_0.id) from invoice i1_0
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id fetch first ? rows only
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id offset ? rows fetch first ? rows only
-- SameKeyKind.fetchWhere
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x'
-- SameKeyKind.fetchWhereId
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=1
-- SameKeyKind.fetchedAndPath
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x' and l1_0.id is not null
-- SameKeyKind.fetchedAndPathId
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=1 order by l1_0.text
-- SameKeyKind.findByLetter
select i1_0.id,i1_0.number from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id where l2_0.id=?
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.findByLetterId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- SameKeyKind.findByLetterIdAndLetterText
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=? and l1_0.text is null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=? and l1_0.text=?
-- SameKeyKind.findByLetterIn
select i1_0.id,i1_0.number from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id where l2_0.id in (?)
-- SameKeyKind.findByLetterIsNotNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null
-- SameKeyKind.findByLetterIsNotNullAndLetterText
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id is not null and l1_0.text is null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id is not null and l1_0.text=?
-- SameKeyKind.findByLetterIsNotNullOrderByLetterTextAsc
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id is not null order by l1_0.text
-- SameKeyKind.findByLetterIsNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.findByLetterOrderByLetterTextAsc
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id is null order by l1_0.text
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id=? order by l1_0.text
-- SameKeyKind.findByLetterText
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- SameKeyKind.findByLetterTextAndLetterIsNotNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l1_0.text is null and l2_0.id is not null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l1_0.text=? and l2_0.id is not null
-- SameKeyKind.findByLetterTextIsNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
-- SameKeyKind.findByLetterTextOrId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null or i1_0.id=?
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? or i1_0.id=?
-- SameKeyKind.findByLetterTextOrderByLetterTextAsc
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null order by l1_0.text
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.text
-- SameKeyKind.findByOrderByLetterIdAsc
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.id
-- SameKeyKind.findByOrderByLetterTextAsc
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text
-- SameKeyKind.findGraphByIdGreaterThan
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id>?
-- SameKeyKind.findGraphPageByIdGreaterThan
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id>?
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id>? fetch first ? rows only
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id>? offset ? rows fetch first ? rows only
-- SameKeyKind.findPageByLetterText
select count(i1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
select count(i1_0.id) from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null fetch first ? rows only
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text is null offset ? rows fetch first ? rows only
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? fetch first ? rows only
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? offset ? rows fetch first ? rows only
-- SameKeyKind.findTop3ByIdGreaterThan
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where i1_0.id>? fetch first ? rows only
-- SameKeyKind.groupById
select l1_0.id,count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.id
-- SameKeyKind.groupByIdOnly
select count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.id order by l1_0.id
-- SameKeyKind.groupByIt
select l1_0.id,i1_0.id,i1_0.number,l1_0.text,count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.id
-- SameKeyKind.groupByItAndOrderById
select l1_0.id,i1_0.id,i1_0.number,l1_0.text,count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x' group by l1_0.id order by count(i1_0.id) desc,l1_0.id desc
-- SameKeyKind.groupByJoined
select l1_0.id,i1_0.id,i1_0.number,l1_0.text,count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.id order by l1_0.id
-- SameKeyKind.groupByProperty
select l1_0.text,count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.text
-- SameKeyKind.isNotNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null
-- SameKeyKind.isNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.joined
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x'
-- SameKeyKind.joinedAndIt
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null and l1_0.text='x'
-- SameKeyKind.joinedAndPath
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x' order by l1_0.text
-- SameKeyKind.joinedBoth
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=1 and l1_0.text='x' order by l1_0.id
-- SameKeyKind.joinedId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.joinedIdOrder
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.id
-- SameKeyKind.joinedIsNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.joinedIt
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- SameKeyKind.joinedOn
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id and l1_0.text='x' where l1_0.id is not null
-- SameKeyKind.joinedOrder
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text
-- SameKeyKind.joinedPage
select count(i1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id fetch first ? rows only
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id offset ? rows fetch first ? rows only
-- SameKeyKind.orderById
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by l1_0.id
-- SameKeyKind.orderByIt
select i1_0.id,i1_0.number from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id order by l2_0.id
-- SameKeyKind.orderByProperty
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text
-- SameKeyKind.select
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectAndOrderById
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id>1 order by l1_0.id
-- SameKeyKind.selectBoth
select i1_0.id,i1_0.number,l1_0.id,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectId
select l1_0.id from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectJoined
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectJoinedBoth
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectJoinedId
select l1_0.id from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.selectProperty
select l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- SameKeyKind.subquery
select l1_0.id,l1_0.text from letter l1_0 where l1_0.id in (select l2_0.id from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id where l2_0.text='x')
-- SameKeyKind.where
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text='x'
-- SameKeyKind.whereAmong
select i1_0.id,i1_0.number from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id where l2_0.id in (?)
-- SameKeyKind.whereId
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=1
-- SameKeyKind.whereSame
select i1_0.id,i1_0.number from invoice i1_0 join letter l2_0 on l2_0.id=i1_0.id where l2_0.id=?
-- RestrictedKind.countByOfferId
select count(a1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=?
-- RestrictedKind.countByOfferText
select count(a1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
select count(a1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- RestrictedKind.countDistinct
select count(distinct a1_0.offer_id) from ad a1_0
-- RestrictedKind.countJoined
select count(distinct o1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.countOfIt
select count(a1_0.offer_id) from ad a1_0
-- RestrictedKind.countOfJoin
select count(a1_0.id) from ad a1_0
-- RestrictedKind.deleteByOfferText
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- RestrictedKind.existsByOfferText
select a1_0.id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null fetch first ? rows only
select a1_0.id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? fetch first ? rows only
-- RestrictedKind.fetch
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.fetchDistinct
select distinct a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.fetchLeft
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.fetchLimit
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by a1_0.id fetch first 5 rows only
-- RestrictedKind.fetchOrder
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text,o1_0.id
-- RestrictedKind.fetchPage
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) fetch first ? rows only
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) offset ? rows fetch first ? rows only
-- RestrictedKind.fetchPageAndTotal
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) fetch first ? rows only
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) offset ? rows fetch first ? rows only
select count(a1_0.id) from ad a1_0
-- RestrictedKind.fetchWhere
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x'
-- RestrictedKind.fetchWhereId
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=1
-- RestrictedKind.fetchedAndPath
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x' and o1_0.id is not null
-- RestrictedKind.fetchedAndPathId
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=1 order by o1_0.text
-- RestrictedKind.findByOffer
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is null
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=?
-- RestrictedKind.findByOfferId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=?
-- RestrictedKind.findByOfferIdAndOfferText
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=? and o1_0.text is null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=? and o1_0.text=?
-- RestrictedKind.findByOfferIn
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id in (?)
-- RestrictedKind.findByOfferIsNotNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is not null
-- RestrictedKind.findByOfferIsNotNullAndOfferText
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is not null and o1_0.text is null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is not null and o1_0.text=?
-- RestrictedKind.findByOfferIsNotNullOrderByOfferTextAsc
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is not null order by o1_0.text
-- RestrictedKind.findByOfferIsNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is null
-- RestrictedKind.findByOfferOrderByOfferTextAsc
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is null order by o1_0.text
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id=? order by o1_0.text
-- RestrictedKind.findByOfferText
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- RestrictedKind.findByOfferTextAndOfferIsNotNull
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null and a1_0.offer_id is not null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? and a1_0.offer_id is not null
-- RestrictedKind.findByOfferTextIsNull
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
-- RestrictedKind.findByOfferTextOrId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null or a1_0.id=?
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? or a1_0.id=?
-- RestrictedKind.findByOfferTextOrderByOfferTextAsc
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null order by o1_0.text
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.text
-- RestrictedKind.findByOrderByOfferIdAsc
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.id
-- RestrictedKind.findByOrderByOfferTextAsc
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text
-- RestrictedKind.findGraphByIdGreaterThan
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.id>?
-- RestrictedKind.findGraphPageByIdGreaterThan
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.id>?
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.id>? fetch first ? rows only
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.id>? offset ? rows fetch first ? rows only
-- RestrictedKind.findPageByOfferText
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null fetch first ? rows only
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null offset ? rows fetch first ? rows only
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? fetch first ? rows only
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? offset ? rows fetch first ? rows only
select count(a1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text is null
select count(a1_0.id) from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- RestrictedKind.findTop3ByIdGreaterThan
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.id>? fetch first ? rows only
-- RestrictedKind.groupById
select a1_0.offer_id,count(a1_0.id) from ad a1_0 group by a1_0.offer_id
-- RestrictedKind.groupByIdOnly
select count(a1_0.id) from ad a1_0 group by a1_0.offer_id order by a1_0.offer_id
-- RestrictedKind.groupByIt
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text,count(a1_0.id) from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) group by o1_0.id
-- RestrictedKind.groupByItAndOrderById
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text,count(a1_0.id) from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x' group by o1_0.id order by count(a1_0.id) desc,a1_0.offer_id desc
-- RestrictedKind.groupByJoined
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text,count(a1_0.id) from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) group by o1_0.id order by o1_0.id
-- RestrictedKind.groupByProperty
select o1_0.text,count(a1_0.id) from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) group by o1_0.text
-- RestrictedKind.isNotNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is not null
-- RestrictedKind.isNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is null
-- RestrictedKind.joined
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x'
-- RestrictedKind.joinedAndIt
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is not null and o1_0.text='x'
-- RestrictedKind.joinedAndPath
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x' order by o1_0.text
-- RestrictedKind.joinedBoth
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=1 and o1_0.text='x' order by o1_0.id
-- RestrictedKind.joinedId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is null
-- RestrictedKind.joinedIdOrder
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.id
-- RestrictedKind.joinedIsNull
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is null
-- RestrictedKind.joinedIt
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is null
-- RestrictedKind.joinedOn
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) and o1_0.text='x' where o1_0.id is not null
-- RestrictedKind.joinedOrder
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text
-- RestrictedKind.joinedPage
select a1_0.id,a1_0.offer_id from ad a1_0
select a1_0.id,a1_0.offer_id from ad a1_0 fetch first ? rows only
select a1_0.id,a1_0.offer_id from ad a1_0 offset ? rows fetch first ? rows only
select count(a1_0.id) from ad a1_0
-- RestrictedKind.orderById
select a1_0.id,a1_0.offer_id from ad a1_0 order by a1_0.offer_id
-- RestrictedKind.orderByIt
select a1_0.id,a1_0.offer_id from ad a1_0 order by a1_0.offer_id
-- RestrictedKind.orderByProperty
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text
-- RestrictedKind.select
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.selectAndOrderById
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id>1 order by a1_0.offer_id
-- RestrictedKind.selectBoth
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.selectId
select a1_0.offer_id from ad a1_0
-- RestrictedKind.selectJoined
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.selectJoinedBoth
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text,a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.selectJoinedId
select o1_0.id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.selectProperty
select o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- RestrictedKind.subquery
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from offer o1_0 where (o1_0.hidden = false) and o1_0.id in (select a1_0.offer_id from ad a1_0 join offer o2_0 on o2_0.id=a1_0.offer_id and (o2_0.hidden = false) where o2_0.text='x')
-- RestrictedKind.where
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text='x'
-- RestrictedKind.whereAmong
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id in (?)
-- RestrictedKind.whereId
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=1
-- RestrictedKind.whereSame
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=?
-- ListKind.countByPagesTitle
select count(c1_0.id) from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title is null
select count(c1_0.id) from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title=?
-- ListKind.countJoined
select count(distinct p1_0.id) from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.countOfJoin
select count(c1_0.id) from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.existsByPagesId
select c1_0.id from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=? fetch first ? rows only
-- ListKind.fetch
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- ListKind.fetchDistinct
select distinct c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- ListKind.fetchLeft
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- ListKind.fetchLimit
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by c1_0.id,p1_0.title desc,p1_0.id
-- ListKind.fetchOrder
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title,p1_0.id,p1_0.title desc,p1_0.id
-- ListKind.fetchPage
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- ListKind.fetchPageAndTotal
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
select count(c1_0.id) from catalog c1_0
-- ListKind.fetchWhere
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title='x' order by p1_0.title desc,p1_0.id
-- ListKind.fetchWhereId
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=1 order by p1_0.title desc,p1_0.id
-- ListKind.findByPagesContains
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where ? in (select p1_0.id from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.findByPagesId
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=?
-- ListKind.findByPagesIdAndPagesTitle
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=? and p1_0.title is null
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=? and p1_0.title=?
-- ListKind.findByPagesIsEmpty
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where not exists(select 1 from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.findByPagesIsNotEmpty
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where exists(select 1 from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.findByPagesTitle
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title is null
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title=?
-- ListKind.findGraphByIdGreaterThan
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id>? order by p1_0.title desc,p1_0.id
-- ListKind.findGraphPageByIdGreaterThan
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id>? order by p1_0.title desc,p1_0.id
-- ListKind.findTop3ByIdGreaterThan
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where c1_0.id>? order by p1_0.title desc,p1_0.id
-- ListKind.isEmpty
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where not exists(select 1 from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.isNotEmpty
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where exists(select 1 from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.joined
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title='x'
-- ListKind.joinedBoth
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=1 and p1_0.title='x' order by p1_0.id
-- ListKind.joinedId
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id is null
-- ListKind.joinedIdOrder
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.id
-- ListKind.joinedIt
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id is null
-- ListKind.joinedOn
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id and p1_0.title='x' where p1_0.id is not null
-- ListKind.joinedOrder
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title
-- ListKind.joinedPage
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id fetch first ? rows only
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id offset ? rows fetch first ? rows only
select count(c1_0.id) from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.memberOf
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where ? in (select p1_0.id from page p1_0 where c1_0.id=p1_0.catalog_id)
-- ListKind.selectJoined
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.selectJoinedBoth
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.selectJoinedId
select p1_0.id from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
-- ListKind.size
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where (select count(*) from page p1_0 where c1_0.id=p1_0.catalog_id)>1
-- RestrictedListKind.countByNoticesText
select count(b1_0.id) from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text is null
select count(b1_0.id) from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text=?
-- RestrictedListKind.countJoined
select count(distinct n1_0.id) from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.countOfJoin
select count(b1_0.id) from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.existsByNoticesId
select b1_0.id from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=? fetch first ? rows only
-- RestrictedListKind.fetch
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.fetchDistinct
select distinct b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.fetchLeft
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.fetchLimit
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) order by b1_0.id
-- RestrictedListKind.fetchOrder
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) order by n1_0.text,n1_0.id
-- RestrictedListKind.fetchPage
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.fetchPageAndTotal
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
select count(b1_0.id) from board b1_0
-- RestrictedListKind.fetchWhere
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text='x'
-- RestrictedListKind.fetchWhereId
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=1
-- RestrictedListKind.findByNoticesContains
select b1_0.id,b1_0.name from board b1_0 where ? in (select n1_0.id from notice n1_0 where (n1_0.hidden = false) and b1_0.id=n1_0.board_id)
-- RestrictedListKind.findByNoticesId
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=?
-- RestrictedListKind.findByNoticesIdAndNoticesText
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=? and n1_0.text is null
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=? and n1_0.text=?
-- RestrictedListKind.findByNoticesIsEmpty
select b1_0.id,b1_0.name from board b1_0 where not exists(select 1 from notice n1_0 where b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- RestrictedListKind.findByNoticesIsNotEmpty
select b1_0.id,b1_0.name from board b1_0 where exists(select 1 from notice n1_0 where b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- RestrictedListKind.findByNoticesText
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text is null
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text=?
-- RestrictedListKind.findGraphByIdGreaterThan
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where b1_0.id>?
-- RestrictedListKind.findGraphPageByIdGreaterThan
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where b1_0.id>?
-- RestrictedListKind.findTop3ByIdGreaterThan
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where b1_0.id>?
-- RestrictedListKind.isEmpty
select b1_0.id,b1_0.name from board b1_0 where not exists(select 1 from notice n1_0 where b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- RestrictedListKind.isNotEmpty
select b1_0.id,b1_0.name from board b1_0 where exists(select 1 from notice n1_0 where b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- RestrictedListKind.joined
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text='x'
-- RestrictedListKind.joinedBoth
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=1 and n1_0.text='x' order by n1_0.id
-- RestrictedListKind.joinedId
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id is null
-- RestrictedListKind.joinedIdOrder
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) order by n1_0.id
-- RestrictedListKind.joinedIt
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id is null
-- RestrictedListKind.joinedOn
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) and n1_0.text='x' where n1_0.id is not null
-- RestrictedListKind.joinedOrder
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) order by n1_0.text
-- RestrictedListKind.joinedPage
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) fetch first ? rows only
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) offset ? rows fetch first ? rows only
select count(b1_0.id) from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.memberOf
select b1_0.id,b1_0.name from board b1_0 where ? in (select n1_0.id from notice n1_0 where (n1_0.hidden = false) and b1_0.id=n1_0.board_id)
-- RestrictedListKind.selectJoined
select n1_0.id,b1_0.id,b1_0.name,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.selectJoinedBoth
select n1_0.id,b1_0.id,b1_0.name,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.selectJoinedId
select n1_0.id from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- RestrictedListKind.size
select b1_0.id,b1_0.name from board b1_0 where (select count(*) from notice n1_0 where (n1_0.hidden = false) and b1_0.id=n1_0.board_id)>1
-- LinkKind.countByLabelsText
select count(d1_0.id) from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text is null
select count(d1_0.id) from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text=?
-- LinkKind.countJoined
select count(distinct l1_0.labels_id) from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id
-- LinkKind.countOfJoin
select count(d1_0.id) from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id
-- LinkKind.existsByLabelsId
select d1_0.id from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id where l1_0.labels_id=? fetch first ? rows only
-- LinkKind.fetch
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- LinkKind.fetchDistinct
select distinct d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- LinkKind.fetchLeft
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- LinkKind.fetchLimit
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by d1_0.id,l1_1.text desc
-- LinkKind.fetchOrder
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text,l1_1.id,l1_1.text desc
-- LinkKind.fetchPage
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- LinkKind.fetchPageAndTotal
select count(d1_0.id) from display d1_0
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- LinkKind.fetchWhere
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text='x' order by l1_1.text desc
-- LinkKind.fetchWhereId
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.labels_id=1 order by l1_1.text desc
-- LinkKind.findByLabelsContains
select d1_0.id,d1_0.name from display d1_0 where ? in (select l1_0.labels_id from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.findByLabelsId
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id where l1_0.labels_id=?
-- LinkKind.findByLabelsIdAndLabelsText
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.labels_id=? and l1_1.text is null
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.labels_id=? and l1_1.text=?
-- LinkKind.findByLabelsIsEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.findByLabelsIsNotEmpty
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.findByLabelsText
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text is null
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text=?
-- LinkKind.findGraphByIdGreaterThan
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where d1_0.id>? order by l1_1.text desc
-- LinkKind.findGraphPageByIdGreaterThan
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where d1_0.id>? order by l1_1.text desc
-- LinkKind.findTop3ByIdGreaterThan
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where d1_0.id>? order by l1_1.text desc
-- LinkKind.isEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.isNotEmpty
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.joined
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text='x'
-- LinkKind.joinedBoth
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.id=1 and l1_1.text='x' order by l1_1.id
-- LinkKind.joinedId
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id where l1_0.labels_id is null
-- LinkKind.joinedIdOrder
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.id
-- LinkKind.joinedIt
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id where l1_0.labels_id is null
-- LinkKind.joinedOn
select d1_0.id,d1_0.name from display d1_0 left join (display_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id) on d1_0.id=l1_0.display_id and l1_1.text='x' where l1_1.id is not null
-- LinkKind.joinedOrder
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text
-- LinkKind.joinedPage
select count(d1_0.id) from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id fetch first ? rows only
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id offset ? rows fetch first ? rows only
-- LinkKind.memberOf
select d1_0.id,d1_0.name from display d1_0 where ? in (select l1_0.labels_id from display_label l1_0 where d1_0.id=l1_0.display_id)
-- LinkKind.selectJoined
select l1_1.id,l1_1.text from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id
-- LinkKind.selectJoinedBoth
select l1_1.id,l1_1.text,d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id
-- LinkKind.selectJoinedId
select l1_0.labels_id from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id
-- LinkKind.size
select d1_0.id,d1_0.name from display d1_0 where (select count(*) from display_label l1_0 where d1_0.id=l1_0.display_id)>1
-- ValuesKind.countByNotes
select count(d1_0.id) from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes is null
select count(d1_0.id) from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes=?
-- ValuesKind.countJoined
select count(distinct n1_0.notes) from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.countOfJoin
select count(d1_0.id) from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetch
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetchDistinct
select distinct d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetchLeft
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetchLimit
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id order by d1_0.id
-- ValuesKind.fetchOrder
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id order by n1_0.notes desc
-- ValuesKind.fetchPage
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetchPageAndTotal
select count(d1_0.id) from display d1_0
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.fetchWhere
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes='x'
-- ValuesKind.findByNotes
select d1_0.id,d1_0.name from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes is null
select d1_0.id,d1_0.name from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes=?
-- ValuesKind.findByNotesContains
select d1_0.id,d1_0.name from display d1_0 where ? in (select n1_0.notes from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- ValuesKind.findByNotesIsEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- ValuesKind.findGraphByIdGreaterThan
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where d1_0.id>?
-- ValuesKind.findGraphPageByIdGreaterThan
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where d1_0.id>?
-- ValuesKind.findTop3ByIdGreaterThan
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where d1_0.id>?
-- ValuesKind.isEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- ValuesKind.isNotEmpty
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- ValuesKind.joined
select d1_0.id,d1_0.name from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes='x'
-- ValuesKind.joinedOrder
select d1_0.id,d1_0.name from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id order by n1_0.notes
-- ValuesKind.joinedPage
select count(d1_0.id) from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id fetch first ? rows only
select d1_0.id,d1_0.name from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id offset ? rows fetch first ? rows only
-- ValuesKind.memberOf
select d1_0.id,d1_0.name from display d1_0 where ? in (select n1_0.notes from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- ValuesKind.selectJoined
select n1_0.notes from display d1_0 join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.selectJoinedBoth
select n1_0.notes,d1_0.id,d1_0.name from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- ValuesKind.size
select d1_0.id,d1_0.name from display d1_0 where (select count(*) from display_notes n1_0 where d1_0.id=n1_0.display_id)>1
-- OrderedValuesKind.countByHints
select count(d1_0.id) from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints is null
select count(d1_0.id) from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints=?
-- OrderedValuesKind.countJoined
select count(distinct h1_0.hints) from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id
-- OrderedValuesKind.countOfJoin
select count(d1_0.id) from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id
-- OrderedValuesKind.fetch
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.fetchDistinct
select distinct d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.fetchLeft
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.fetchLimit
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id order by d1_0.id,h1_0.hints
-- OrderedValuesKind.fetchOrder
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints desc,h1_0.hints
-- OrderedValuesKind.fetchPage
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.fetchPageAndTotal
select count(d1_0.id) from display d1_0
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.fetchWhere
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints='x' order by h1_0.hints
-- OrderedValuesKind.findByHints
select d1_0.id,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints is null
select d1_0.id,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints=?
-- OrderedValuesKind.findByHintsContains
select d1_0.id,d1_0.name from display d1_0 where ? in (select h1_0.hints from display_hints h1_0 where d1_0.id=h1_0.display_id)
-- OrderedValuesKind.findByHintsIsEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_hints h1_0 where d1_0.id=h1_0.display_id)
-- OrderedValuesKind.findGraphByIdGreaterThan
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where d1_0.id>? order by h1_0.hints
-- OrderedValuesKind.findGraphPageByIdGreaterThan
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where d1_0.id>? order by h1_0.hints
-- OrderedValuesKind.findTop3ByIdGreaterThan
select d1_0.id,h1_0.display_id,h1_0.hints,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id where d1_0.id>? order by h1_0.hints
-- OrderedValuesKind.isEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_hints h1_0 where d1_0.id=h1_0.display_id)
-- OrderedValuesKind.isNotEmpty
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_hints h1_0 where d1_0.id=h1_0.display_id)
-- OrderedValuesKind.joined
select d1_0.id,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id where h1_0.hints='x'
-- OrderedValuesKind.joinedOrder
select d1_0.id,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id order by h1_0.hints
-- OrderedValuesKind.joinedPage
select count(d1_0.id) from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id
select d1_0.id,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id fetch first ? rows only
select d1_0.id,d1_0.name from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id offset ? rows fetch first ? rows only
-- OrderedValuesKind.memberOf
select d1_0.id,d1_0.name from display d1_0 where ? in (select h1_0.hints from display_hints h1_0 where d1_0.id=h1_0.display_id)
-- OrderedValuesKind.selectJoined
select h1_0.hints from display d1_0 join display_hints h1_0 on d1_0.id=h1_0.display_id
-- OrderedValuesKind.selectJoinedBoth
select h1_0.hints,d1_0.id,d1_0.name from display d1_0 left join display_hints h1_0 on d1_0.id=h1_0.display_id
-- OrderedValuesKind.size
select d1_0.id,d1_0.name from display d1_0 where (select count(*) from display_hints h1_0 where d1_0.id=h1_0.display_id)>1
-- KindsOfQueryDsl.embeddedAliasAndOrder
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=? order by v1_0.name
-- KindsOfQueryDsl.embeddedCount
select count(b1_0.via_id) from branch b1_0
-- KindsOfQueryDsl.embeddedFetchAndOrder
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id left join maker v2_0 on v2_0.id=b1_0.via_id order by v2_0.name
-- KindsOfQueryDsl.embeddedFetchAndWhere
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? order by v1_0.name
-- KindsOfQueryDsl.embeddedFetchPage
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.embeddedFirst
select b1_0.id,b1_0.phone,v1_0.id,v1_0.name from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id fetch first ? rows only
-- KindsOfQueryDsl.embeddedGroup
select v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id group by v1_0.name
-- KindsOfQueryDsl.embeddedIsNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is null
-- KindsOfQueryDsl.embeddedJoined
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? order by v1_0.id
-- KindsOfQueryDsl.embeddedJoinedId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=?
-- KindsOfQueryDsl.embeddedOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name desc
-- KindsOfQueryDsl.embeddedOrderBeforeWhere
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? order by v1_0.name
-- KindsOfQueryDsl.embeddedOrderId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.id
-- KindsOfQueryDsl.embeddedOrderTwice
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name,v1_0.id desc
-- KindsOfQueryDsl.embeddedSelect
select v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- KindsOfQueryDsl.embeddedSelectAndOrder
select v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id order by v1_0.name
-- KindsOfQueryDsl.embeddedSelectJoined
select v1_0.id,v1_0.name from branch b1_0 join maker v1_0 on v1_0.id=b1_0.via_id
-- KindsOfQueryDsl.embeddedWhere
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id where v2_0.name=?
-- KindsOfQueryDsl.embeddedWhereAndOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id where v2_0.name=? order by v2_0.name
-- KindsOfQueryDsl.embeddedWhereAndOrderId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.name=? order by v1_0.id
-- KindsOfQueryDsl.embeddedWhereId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=?
-- KindsOfQueryDsl.embeddedWhereIdAndOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 left join maker v1_0 on v1_0.id=b1_0.via_id where v1_0.id=? order by v1_0.name
-- KindsOfQueryDsl.embeddedWhereIdAndOrderId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=? order by b1_0.via_id
-- KindsOfQueryDsl.embeddedWhereItAndOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id where b1_0.via_id is not null order by v2_0.name
-- KindsOfQueryDsl.furtherId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.city_id=? order by b1_0.city_id
-- KindsOfQueryDsl.furtherOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id order by c1_0.name
-- KindsOfQueryDsl.furtherOrderAndWhere
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id left join city c1_0 on c1_0.id=b1_0.city_id where b1_0.name=? order by c1_0.name
-- KindsOfQueryDsl.furtherWhereAndOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer b1_0 on b1_0.id=p1_0.buyer_id join city c1_0 on c1_0.id=b1_0.city_id where c1_0.name=? order by b1_0.name
-- KindsOfQueryDsl.linkAny
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_label l1_0 join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text=? and d1_0.id=l1_0.display_id)
-- KindsOfQueryDsl.linkAnyId
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display_label l1_0 where l1_0.labels_id=? and d1_0.id=l1_0.display_id)
-- KindsOfQueryDsl.linkFetch
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- KindsOfQueryDsl.linkFetchPage
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- KindsOfQueryDsl.linkFirst
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- KindsOfQueryDsl.linkIsEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_label l1_0 where d1_0.id=l1_0.display_id)
-- KindsOfQueryDsl.linkJoined
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id where l1_0.labels_id=? order by l1_1.text
-- KindsOfQueryDsl.linkJoinedOrderId
select d1_0.id,d1_0.name from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.id
-- KindsOfQueryDsl.linkSelectJoined
select l1_1.id,l1_1.text from display d1_0 join display_label l1_0 on d1_0.id=l1_0.display_id join label l1_1 on l1_1.id=l1_0.labels_id
-- KindsOfQueryDsl.linkSize
select d1_0.id,d1_0.name from display d1_0 where (select count(*) from display_label l1_0 where d1_0.id=l1_0.display_id)>?
-- KindsOfQueryDsl.listAny
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where exists(select 1 from page p1_0 where p1_0.title=? and c1_0.id=p1_0.catalog_id)
-- KindsOfQueryDsl.listAnyId
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where exists(select 1 from page p1_0 where p1_0.id=? and c1_0.id=p1_0.catalog_id)
-- KindsOfQueryDsl.listFetch
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- KindsOfQueryDsl.listFetchPage
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- KindsOfQueryDsl.listFirst
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- KindsOfQueryDsl.listIsEmpty
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where not exists(select 1 from page p1_0 where c1_0.id=p1_0.catalog_id)
-- KindsOfQueryDsl.listJoined
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id=? order by p1_0.title
-- KindsOfQueryDsl.listJoinedOrderId
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.id
-- KindsOfQueryDsl.listSelectJoined
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog c1_0 join page p1_0 on c1_0.id=p1_0.catalog_id
-- KindsOfQueryDsl.listSize
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 where (select count(*) from page p1_0 where c1_0.id=p1_0.catalog_id)>?
-- KindsOfQueryDsl.otherColumnAliasAndOrder
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=? order by c1_0.name
-- KindsOfQueryDsl.otherColumnCount
select count(s1_0.coded) from scan s1_0
-- KindsOfQueryDsl.otherColumnFetchAndOrder
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded left join coded c2_0 on c2_0.code=s1_0.coded order by c2_0.name
-- KindsOfQueryDsl.otherColumnFetchAndWhere
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.name
-- KindsOfQueryDsl.otherColumnFetchPage
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.otherColumnFirst
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded fetch first ? rows only
-- KindsOfQueryDsl.otherColumnGroup
select c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded group by c1_0.name
-- KindsOfQueryDsl.otherColumnIsNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is null
-- KindsOfQueryDsl.otherColumnJoined
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.id
-- KindsOfQueryDsl.otherColumnJoinedId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=?
-- KindsOfQueryDsl.otherColumnOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name desc
-- KindsOfQueryDsl.otherColumnOrderBeforeWhere
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.name
-- KindsOfQueryDsl.otherColumnOrderId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.id
-- KindsOfQueryDsl.otherColumnOrderTwice
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name,c1_0.id desc
-- KindsOfQueryDsl.otherColumnSelect
select c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- KindsOfQueryDsl.otherColumnSelectAndOrder
select c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name
-- KindsOfQueryDsl.otherColumnSelectJoined
select c1_0.id,c1_0.code,c1_0.name from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded
-- KindsOfQueryDsl.otherColumnWhere
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- KindsOfQueryDsl.otherColumnWhereAndOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.name
-- KindsOfQueryDsl.otherColumnWhereAndOrderId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.id
-- KindsOfQueryDsl.otherColumnWhereId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=?
-- KindsOfQueryDsl.otherColumnWhereIdAndOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=? order by c1_0.name
-- KindsOfQueryDsl.otherColumnWhereIdAndOrderId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=? order by c1_0.id
-- KindsOfQueryDsl.otherColumnWhereItAndOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is not null order by c1_0.name
-- KindsOfQueryDsl.otherSideAliasAndOrder
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? order by c1_0.number
-- KindsOfQueryDsl.otherSideCount
select count(c1_0.id) from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- KindsOfQueryDsl.otherSideFetchAndOrder
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id left join card c2_0 on m1_0.id=c2_0.member_id order by c2_0.number
-- KindsOfQueryDsl.otherSideFetchAndWhere
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- KindsOfQueryDsl.otherSideFetchPage
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.otherSideFirst
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id fetch first ? rows only
-- KindsOfQueryDsl.otherSideGroup
select c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id group by c1_0.number
-- KindsOfQueryDsl.otherSideIsNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- KindsOfQueryDsl.otherSideJoined
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.id
-- KindsOfQueryDsl.otherSideJoinedId
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- KindsOfQueryDsl.otherSideOrder
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number desc
-- KindsOfQueryDsl.otherSideOrderBeforeWhere
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- KindsOfQueryDsl.otherSideOrderId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.id
-- KindsOfQueryDsl.otherSideOrderTwice
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number,c1_0.id desc
-- KindsOfQueryDsl.otherSideSelect
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- KindsOfQueryDsl.otherSideSelectAndOrder
select c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number
-- KindsOfQueryDsl.otherSideSelectJoined
select c1_0.id,m1_0.id,m1_0.name,c1_0.number from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id
-- KindsOfQueryDsl.otherSideWhere
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- KindsOfQueryDsl.otherSideWhereAndOrder
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- KindsOfQueryDsl.otherSideWhereAndOrderId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.id
-- KindsOfQueryDsl.otherSideWhereId
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- KindsOfQueryDsl.otherSideWhereIdAndOrder
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? order by c1_0.number
-- KindsOfQueryDsl.otherSideWhereIdAndOrderId
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=? order by c1_0.id
-- KindsOfQueryDsl.otherSideWhereItAndOrder
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null order by c1_0.number
-- KindsOfQueryDsl.ownerBetween
select p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog_order co1_0 join catalog c1_0 on c1_0.id=co1_0.catalog_id join page p1_0 on c1_0.id=p1_0.catalog_id
-- KindsOfQueryDsl.ownerBetweenAndRoot
select co1_0.id,co1_0.catalog_id,p1_0.id,c1_0.id,c1_0.maker_id,c1_0.name,p1_0.printer_id,p1_0.title from catalog_order co1_0 join catalog c1_0 on c1_0.id=co1_0.catalog_id join page p1_0 on c1_0.id=p1_0.catalog_id
-- KindsOfQueryDsl.plainAliasAndOrder
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=? order by gf1_0.name
-- KindsOfQueryDsl.plainCount
select count(p1_0.gift_for_id) from purchase p1_0
-- KindsOfQueryDsl.plainFetchAndOrder
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id left join buyer gf2_0 on gf2_0.id=p1_0.gift_for_id order by gf2_0.name
-- KindsOfQueryDsl.plainFetchAndWhere
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.name
-- KindsOfQueryDsl.plainFetchPage
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.plainFirst
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id fetch first ? rows only
-- KindsOfQueryDsl.plainGroup
select gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id group by gf1_0.name
-- KindsOfQueryDsl.plainIsNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is null
-- KindsOfQueryDsl.plainJoined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.id
-- KindsOfQueryDsl.plainJoinedId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=?
-- KindsOfQueryDsl.plainOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name desc
-- KindsOfQueryDsl.plainOrderBeforeWhere
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.name
-- KindsOfQueryDsl.plainOrderId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.id
-- KindsOfQueryDsl.plainOrderTwice
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name,gf1_0.id desc
-- KindsOfQueryDsl.plainSelect
select gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- KindsOfQueryDsl.plainSelectAndOrder
select gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name
-- KindsOfQueryDsl.plainSelectJoined
select gf1_0.id,gf1_0.city_id,gf1_0.name from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id
-- KindsOfQueryDsl.plainWhere
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- KindsOfQueryDsl.plainWhereAndOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.name
-- KindsOfQueryDsl.plainWhereAndOrderId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.id
-- KindsOfQueryDsl.plainWhereId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=?
-- KindsOfQueryDsl.plainWhereIdAndOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id=? order by gf1_0.name
-- KindsOfQueryDsl.plainWhereIdAndOrderId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=? order by p1_0.gift_for_id
-- KindsOfQueryDsl.plainWhereItAndOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is not null order by gf1_0.name
-- KindsOfQueryDsl.requiredAliasAndOrder
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=? order by p1_0.total
-- KindsOfQueryDsl.requiredCount
select count(r1_0.purchase_id) from refund r1_0
-- KindsOfQueryDsl.requiredFetchAndOrder
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id left join purchase p2_0 on p2_0.id=r1_0.purchase_id order by p2_0.total
-- KindsOfQueryDsl.requiredFetchAndWhere
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.total
-- KindsOfQueryDsl.requiredFetchPage
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.requiredFirst
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id fetch first ? rows only
-- KindsOfQueryDsl.requiredGroup
select p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id group by p1_0.total
-- KindsOfQueryDsl.requiredIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is null
-- KindsOfQueryDsl.requiredJoined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.id
-- KindsOfQueryDsl.requiredJoinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=?
-- KindsOfQueryDsl.requiredKeyAliasAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=? order by r2_0.name
-- KindsOfQueryDsl.requiredKeyCount
select count(r1_0.made_in) from refund r1_0
-- KindsOfQueryDsl.requiredKeyFetchAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in left join region r3_0 on r3_0.id=r1_0.made_in order by r3_0.name
-- KindsOfQueryDsl.requiredKeyFetchAndWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.name
-- KindsOfQueryDsl.requiredKeyFetchPage
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.requiredKeyFirst
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in fetch first ? rows only
-- KindsOfQueryDsl.requiredKeyGroup
select r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in group by r2_0.name
-- KindsOfQueryDsl.requiredKeyIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is null
-- KindsOfQueryDsl.requiredKeyJoined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.id
-- KindsOfQueryDsl.requiredKeyJoinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=?
-- KindsOfQueryDsl.requiredKeyOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name desc
-- KindsOfQueryDsl.requiredKeyOrderBeforeWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.name
-- KindsOfQueryDsl.requiredKeyOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.id
-- KindsOfQueryDsl.requiredKeyOrderTwice
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name,r2_0.id desc
-- KindsOfQueryDsl.requiredKeySelect
select r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- KindsOfQueryDsl.requiredKeySelectAndOrder
select r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name
-- KindsOfQueryDsl.requiredKeySelectJoined
select r2_0.id,r2_0.name from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in
-- KindsOfQueryDsl.requiredKeyWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- KindsOfQueryDsl.requiredKeyWhereAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.name
-- KindsOfQueryDsl.requiredKeyWhereAndOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.id
-- KindsOfQueryDsl.requiredKeyWhereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=?
-- KindsOfQueryDsl.requiredKeyWhereIdAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id=? order by r2_0.name
-- KindsOfQueryDsl.requiredKeyWhereIdAndOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=? order by r1_0.made_in
-- KindsOfQueryDsl.requiredKeyWhereItAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is not null order by r2_0.name
-- KindsOfQueryDsl.requiredOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total desc
-- KindsOfQueryDsl.requiredOrderBeforeWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.total
-- KindsOfQueryDsl.requiredOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.id
-- KindsOfQueryDsl.requiredOrderTwice
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total,p1_0.id desc
-- KindsOfQueryDsl.requiredOtherSideAliasAndOrder
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideCount
select count(sk1_0.id) from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- KindsOfQueryDsl.requiredOtherSideFetchAndOrder
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id left join safe_key sk2_0 on s1_0.id=sk2_0.safe_id order by sk2_0.shape
-- KindsOfQueryDsl.requiredOtherSideFetchAndWhere
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideFetchPage
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.requiredOtherSideFirst
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id fetch first ? rows only
-- KindsOfQueryDsl.requiredOtherSideGroup
select sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id group by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideIsNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- KindsOfQueryDsl.requiredOtherSideJoined
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.id
-- KindsOfQueryDsl.requiredOtherSideJoinedId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- KindsOfQueryDsl.requiredOtherSideOrder
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape desc
-- KindsOfQueryDsl.requiredOtherSideOrderBeforeWhere
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideOrderId
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.id
-- KindsOfQueryDsl.requiredOtherSideOrderTwice
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape,sk1_0.id desc
-- KindsOfQueryDsl.requiredOtherSideSelect
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- KindsOfQueryDsl.requiredOtherSideSelectAndOrder
select sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideSelectJoined
select sk1_0.id,s1_0.id,s1_0.name,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id
-- KindsOfQueryDsl.requiredOtherSideWhere
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- KindsOfQueryDsl.requiredOtherSideWhereAndOrder
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideWhereAndOrderId
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.id
-- KindsOfQueryDsl.requiredOtherSideWhereId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- KindsOfQueryDsl.requiredOtherSideWhereIdAndOrder
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? order by sk1_0.shape
-- KindsOfQueryDsl.requiredOtherSideWhereIdAndOrderId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=? order by sk1_0.id
-- KindsOfQueryDsl.requiredOtherSideWhereItAndOrder
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null order by sk1_0.shape
-- KindsOfQueryDsl.requiredSelect
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- KindsOfQueryDsl.requiredSelectAndOrder
select p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total
-- KindsOfQueryDsl.requiredSelectJoined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- KindsOfQueryDsl.requiredWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- KindsOfQueryDsl.requiredWhereAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.total
-- KindsOfQueryDsl.requiredWhereAndOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.id
-- KindsOfQueryDsl.requiredWhereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=?
-- KindsOfQueryDsl.requiredWhereIdAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id=? order by p1_0.total
-- KindsOfQueryDsl.requiredWhereIdAndOrderId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=? order by r1_0.purchase_id
-- KindsOfQueryDsl.requiredWhereItAndOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.purchase_id is not null order by p1_0.total
-- KindsOfQueryDsl.restrictedAliasAndOrder
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=? order by o1_0.text
-- KindsOfQueryDsl.restrictedCount
select count(a1_0.offer_id) from ad a1_0
-- KindsOfQueryDsl.restrictedFetchAndOrder
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) left join offer o2_0 on o2_0.id=a1_0.offer_id and (o2_0.hidden = false) order by o2_0.text
-- KindsOfQueryDsl.restrictedFetchAndWhere
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.text
-- KindsOfQueryDsl.restrictedFetchPage
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.restrictedFirst
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) fetch first ? rows only
-- KindsOfQueryDsl.restrictedGroup
select o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) group by o1_0.text
-- KindsOfQueryDsl.restrictedIsNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is null
-- KindsOfQueryDsl.restrictedJoined
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.id
-- KindsOfQueryDsl.restrictedJoinedId
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=?
-- KindsOfQueryDsl.restrictedListAny
select b1_0.id,b1_0.name from board b1_0 where exists(select 1 from notice n1_0 where n1_0.text=? and b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- KindsOfQueryDsl.restrictedListAnyId
select b1_0.id,b1_0.name from board b1_0 where exists(select 1 from notice n1_0 where n1_0.id=? and b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- KindsOfQueryDsl.restrictedListFetch
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- KindsOfQueryDsl.restrictedListFetchPage
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- KindsOfQueryDsl.restrictedListFirst
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- KindsOfQueryDsl.restrictedListIsEmpty
select b1_0.id,b1_0.name from board b1_0 where not exists(select 1 from notice n1_0 where b1_0.id=n1_0.board_id and (n1_0.hidden = false))
-- KindsOfQueryDsl.restrictedListJoined
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id=? order by n1_0.text
-- KindsOfQueryDsl.restrictedListJoinedOrderId
select b1_0.id,b1_0.name from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) order by n1_0.id
-- KindsOfQueryDsl.restrictedListSelectJoined
select n1_0.id,b1_0.id,b1_0.name,n1_0.hidden,n1_0.text from board b1_0 join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- KindsOfQueryDsl.restrictedListSize
select b1_0.id,b1_0.name from board b1_0 where (select count(*) from notice n1_0 where (n1_0.hidden = false) and b1_0.id=n1_0.board_id)>?
-- KindsOfQueryDsl.restrictedOrder
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text desc
-- KindsOfQueryDsl.restrictedOrderBeforeWhere
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.text
-- KindsOfQueryDsl.restrictedOrderId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.id
-- KindsOfQueryDsl.restrictedOrderTwice
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text,o1_0.id desc
-- KindsOfQueryDsl.restrictedSelect
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- KindsOfQueryDsl.restrictedSelectAndOrder
select o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text
-- KindsOfQueryDsl.restrictedSelectJoined
select o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false)
-- KindsOfQueryDsl.restrictedWhere
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- KindsOfQueryDsl.restrictedWhereAndOrder
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.text
-- KindsOfQueryDsl.restrictedWhereAndOrderId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.id
-- KindsOfQueryDsl.restrictedWhereId
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=?
-- KindsOfQueryDsl.restrictedWhereIdAndOrder
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id=? order by o1_0.text
-- KindsOfQueryDsl.restrictedWhereIdAndOrderId
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=? order by a1_0.offer_id
-- KindsOfQueryDsl.restrictedWhereItAndOrder
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is not null order by o1_0.text
-- KindsOfQueryDsl.sameKeyAliasAndOrder
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=? order by l1_0.text
-- KindsOfQueryDsl.sameKeyCount
select count(l1_0.id) from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- KindsOfQueryDsl.sameKeyFetchAndOrder
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id left join letter l2_0 on l2_0.id=i1_0.id order by l2_0.text
-- KindsOfQueryDsl.sameKeyFetchAndWhere
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.text
-- KindsOfQueryDsl.sameKeyFetchPage
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id offset ? rows fetch first ? rows only
-- KindsOfQueryDsl.sameKeyFirst
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id fetch first ? rows only
-- KindsOfQueryDsl.sameKeyGroup
select l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id group by l1_0.text
-- KindsOfQueryDsl.sameKeyIsNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- KindsOfQueryDsl.sameKeyJoined
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.id
-- KindsOfQueryDsl.sameKeyJoinedId
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- KindsOfQueryDsl.sameKeyOrder
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text desc
-- KindsOfQueryDsl.sameKeyOrderBeforeWhere
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.text
-- KindsOfQueryDsl.sameKeyOrderId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.id
-- KindsOfQueryDsl.sameKeyOrderTwice
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text,l1_0.id desc
-- KindsOfQueryDsl.sameKeySelect
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- KindsOfQueryDsl.sameKeySelectAndOrder
select l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text
-- KindsOfQueryDsl.sameKeySelectJoined
select l1_0.id,i1_0.id,i1_0.number,l1_0.text from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id
-- KindsOfQueryDsl.sameKeyWhere
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- KindsOfQueryDsl.sameKeyWhereAndOrder
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.text
-- KindsOfQueryDsl.sameKeyWhereAndOrderId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.id
-- KindsOfQueryDsl.sameKeyWhereId
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- KindsOfQueryDsl.sameKeyWhereIdAndOrder
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=? order by l1_0.text
-- KindsOfQueryDsl.sameKeyWhereIdAndOrderId
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=? order by l1_0.id
-- KindsOfQueryDsl.sameKeyWhereItAndOrder
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null order by l1_0.text
-- KindsOfQueryDsl.twoWays
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.name=? order by gf1_0.name
-- KindsOfQueryDsl.twoWaysAndFetch
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,st1_0.id,st1_0.country_id,st1_0.name,p1_0.total from purchase p1_0 left join city st1_0 on st1_0.id=p1_0.sent_to_id left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join buyer b1_0 on b1_0.id=p1_0.buyer_id where b1_0.name=? order by gf1_0.name
-- KindsOfQueryDsl.unusedBeforeUsed
select e1_0.id,e1_0.complaint_id from escalation e1_0 join complaint c1_0 on c1_0.id=e1_0.complaint_id join refund r1_0 on r1_0.id=c1_0.refund_id
-- KindsOfQueryDsl.unusedChain
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id
-- KindsOfQueryDsl.valuesAny
select d1_0.id,d1_0.name from display d1_0 where exists(select 1 from display d2_0 join display_notes n1_0 on d2_0.id=n1_0.display_id where d2_0.id=d1_0.id and n1_0.notes=?)
-- KindsOfQueryDsl.valuesContains
select d1_0.id,d1_0.name from display d1_0 where ? in (select n1_0.notes from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- KindsOfQueryDsl.valuesFetch
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- KindsOfQueryDsl.valuesFetchPage
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- KindsOfQueryDsl.valuesFirst
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- KindsOfQueryDsl.valuesIsEmpty
select d1_0.id,d1_0.name from display d1_0 where not exists(select 1 from display_notes n1_0 where d1_0.id=n1_0.display_id)
-- KindsOfQueryDsl.valuesSize
select d1_0.id,d1_0.name from display d1_0 where (select count(*) from display_notes n1_0 where d1_0.id=n1_0.display_id)>?
-- KindsOfCriteria.embeddedIsNull
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id is null
-- KindsOfCriteria.embeddedOrder
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id order by v2_0.name
-- KindsOfCriteria.embeddedWhere
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 join maker v2_0 on v2_0.id=b1_0.via_id where v2_0.name=?
-- KindsOfCriteria.embeddedWhereId
select b1_0.id,b1_0.phone,b1_0.via_id from branch b1_0 where b1_0.via_id=?
-- KindsOfCriteria.linkFetchPage
select d1_0.id,l1_0.display_id,l1_1.id,l1_1.text,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id order by l1_1.text desc
-- KindsOfCriteria.linkJoined
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.text=?
-- KindsOfCriteria.linkJoinedId
select d1_0.id,d1_0.name from display d1_0 left join display_label l1_0 on d1_0.id=l1_0.display_id left join label l1_1 on l1_1.id=l1_0.labels_id where l1_1.id is not null order by l1_1.id
-- KindsOfCriteria.listFetchPage
select c1_0.id,c1_0.maker_id,c1_0.name,p1_0.catalog_id,p1_0.id,p1_0.printer_id,p1_0.title from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id order by p1_0.title desc,p1_0.id
-- KindsOfCriteria.listJoined
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.title=?
-- KindsOfCriteria.listJoinedId
select c1_0.id,c1_0.maker_id,c1_0.name from catalog c1_0 left join page p1_0 on c1_0.id=p1_0.catalog_id where p1_0.id is not null order by p1_0.id
-- KindsOfCriteria.otherColumnFetchPage
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded fetch first ? rows only
-- KindsOfCriteria.otherColumnFetchedAndPath
select s1_0.id,c1_0.id,c1_0.code,c1_0.name,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded join coded c2_0 on c2_0.code=s1_0.coded where c2_0.name=? and s1_0.coded is not null
-- KindsOfCriteria.otherColumnInnerAndIt
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.code is not null and c1_0.name=?
-- KindsOfCriteria.otherColumnInnerAndPath
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=? order by c1_0.name
-- KindsOfCriteria.otherColumnIsNull
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 where s1_0.coded is null
-- KindsOfCriteria.otherColumnJoined
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- KindsOfCriteria.otherColumnJoinedAndIt
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where s1_0.coded is not null and c1_0.name=?
-- KindsOfCriteria.otherColumnJoinedAndPath
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded join coded c2_0 on c2_0.code=s1_0.coded where c2_0.name=? order by c1_0.name
-- KindsOfCriteria.otherColumnJoinedId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 left join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id is not null order by c1_0.id
-- KindsOfCriteria.otherColumnOrder
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded order by c1_0.name
-- KindsOfCriteria.otherColumnWhere
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.name=?
-- KindsOfCriteria.otherColumnWhereId
select s1_0.id,s1_0.coded,s1_0.later from scan s1_0 join coded c1_0 on c1_0.code=s1_0.coded where c1_0.id=?
-- KindsOfCriteria.otherSideFetchPage
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id fetch first ? rows only
-- KindsOfCriteria.otherSideFetchedAndPath
select m1_0.id,c1_0.id,c1_0.number,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? and c1_0.id is not null
-- KindsOfCriteria.otherSideInnerAndIt
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null and c1_0.number=?
-- KindsOfCriteria.otherSideInnerAndPath
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- KindsOfCriteria.otherSideIsNull
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is null
-- KindsOfCriteria.otherSideJoined
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- KindsOfCriteria.otherSideJoinedAndIt
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null and c1_0.number=?
-- KindsOfCriteria.otherSideJoinedAndPath
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=? order by c1_0.number
-- KindsOfCriteria.otherSideJoinedId
select m1_0.id,m1_0.name from member m1_0 left join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id is not null order by c1_0.id
-- KindsOfCriteria.otherSideOrder
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id order by c1_0.number
-- KindsOfCriteria.otherSideWhere
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.number=?
-- KindsOfCriteria.otherSideWhereId
select m1_0.id,m1_0.name from member m1_0 join card c1_0 on m1_0.id=c1_0.member_id where c1_0.id=?
-- KindsOfCriteria.plainFetchPage
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id fetch first ? rows only
-- KindsOfCriteria.plainFetchedAndPath
select p1_0.id,p1_0.buyer_id,gf1_0.id,gf1_0.city_id,gf1_0.name,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join buyer gf2_0 on gf2_0.id=p1_0.gift_for_id where gf2_0.name=? and p1_0.gift_for_id is not null
-- KindsOfCriteria.plainInnerAndIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is not null and gf1_0.name=?
-- KindsOfCriteria.plainInnerAndPath
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=? order by gf1_0.name
-- KindsOfCriteria.plainIsNull
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id is null
-- KindsOfCriteria.plainJoined
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- KindsOfCriteria.plainJoinedAndIt
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where p1_0.gift_for_id is not null and gf1_0.name=?
-- KindsOfCriteria.plainJoinedAndPath
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id join buyer gf2_0 on gf2_0.id=p1_0.gift_for_id where gf2_0.name=? order by gf1_0.name
-- KindsOfCriteria.plainJoinedId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 left join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.id is not null order by gf1_0.id
-- KindsOfCriteria.plainOrder
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id order by gf1_0.name
-- KindsOfCriteria.plainWhere
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 join buyer gf1_0 on gf1_0.id=p1_0.gift_for_id where gf1_0.name=?
-- KindsOfCriteria.plainWhereId
select p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total from purchase p1_0 where p1_0.gift_for_id=?
-- KindsOfCriteria.requiredFetchPage
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id fetch first ? rows only
-- KindsOfCriteria.requiredFetchedAndPath
select r1_0.id,r1_0.purchase_id,p1_0.id,p1_0.buyer_id,p1_0.gift_for_id,p1_0.sent_to_id,p1_0.total,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id join purchase p2_0 on p2_0.id=r1_0.purchase_id where p2_0.total=? and r1_0.purchase_id is not null
-- KindsOfCriteria.requiredInnerAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is not null and p1_0.total=?
-- KindsOfCriteria.requiredInnerAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=? order by p1_0.total
-- KindsOfCriteria.requiredIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id is null
-- KindsOfCriteria.requiredJoined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- KindsOfCriteria.requiredJoinedAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where r1_0.purchase_id is not null and p1_0.total=?
-- KindsOfCriteria.requiredJoinedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id join purchase p2_0 on p2_0.id=r1_0.purchase_id where p2_0.total=? order by p1_0.total
-- KindsOfCriteria.requiredJoinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.id is not null order by p1_0.id
-- KindsOfCriteria.requiredKeyFetchPage
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in fetch first ? rows only
-- KindsOfCriteria.requiredKeyFetchedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r2_0.id,r2_0.name,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in join region r4_0 on r4_0.id=r1_0.made_in where r4_0.name=? and r1_0.made_in is not null
-- KindsOfCriteria.requiredKeyInnerAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is not null and r2_0.name=?
-- KindsOfCriteria.requiredKeyInnerAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=? order by r2_0.name
-- KindsOfCriteria.requiredKeyIsNull
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in is null
-- KindsOfCriteria.requiredKeyJoined
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- KindsOfCriteria.requiredKeyJoinedAndIt
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r1_0.made_in is not null and r2_0.name=?
-- KindsOfCriteria.requiredKeyJoinedAndPath
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in join region r4_0 on r4_0.id=r1_0.made_in where r4_0.name=? order by r2_0.name
-- KindsOfCriteria.requiredKeyJoinedId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 left join region r2_0 on r2_0.id=r1_0.made_in where r2_0.id is not null order by r2_0.id
-- KindsOfCriteria.requiredKeyOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in order by r2_0.name
-- KindsOfCriteria.requiredKeyWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join region r2_0 on r2_0.id=r1_0.made_in where r2_0.name=?
-- KindsOfCriteria.requiredKeyWhereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.made_in=?
-- KindsOfCriteria.requiredOrder
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id order by p1_0.total
-- KindsOfCriteria.requiredOtherSideFetchPage
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id fetch first ? rows only
-- KindsOfCriteria.requiredOtherSideFetchedAndPath
select s1_0.id,s1_0.name,sk1_0.id,sk1_0.shape from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? and sk1_0.id is not null
-- KindsOfCriteria.requiredOtherSideInnerAndIt
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null and sk1_0.shape=?
-- KindsOfCriteria.requiredOtherSideInnerAndPath
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- KindsOfCriteria.requiredOtherSideIsNull
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is null
-- KindsOfCriteria.requiredOtherSideJoined
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- KindsOfCriteria.requiredOtherSideJoinedAndIt
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null and sk1_0.shape=?
-- KindsOfCriteria.requiredOtherSideJoinedAndPath
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=? order by sk1_0.shape
-- KindsOfCriteria.requiredOtherSideJoinedId
select s1_0.id,s1_0.name from safe s1_0 left join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id is not null order by sk1_0.id
-- KindsOfCriteria.requiredOtherSideOrder
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id order by sk1_0.shape
-- KindsOfCriteria.requiredOtherSideWhere
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.shape=?
-- KindsOfCriteria.requiredOtherSideWhereId
select s1_0.id,s1_0.name from safe s1_0 join safe_key sk1_0 on s1_0.id=sk1_0.safe_id where sk1_0.id=?
-- KindsOfCriteria.requiredWhere
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 join purchase p1_0 on p1_0.id=r1_0.purchase_id where p1_0.total=?
-- KindsOfCriteria.requiredWhereId
select r1_0.id,r1_0.purchase_id,r1_0.made_in,r1_0.replacement_id from refund r1_0 where r1_0.purchase_id=?
-- KindsOfCriteria.restrictedFetchPage
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) fetch first ? rows only
-- KindsOfCriteria.restrictedFetchedAndPath
select a1_0.id,a1_0.offer_id,o1_0.id,o1_0.hidden,o1_0.leaflet_id,o1_0.maker_id,o1_0.text from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) join offer o2_0 on o2_0.id=a1_0.offer_id and (o2_0.hidden = false) where o2_0.text=? and a1_0.offer_id is not null
-- KindsOfCriteria.restrictedInnerAndIt
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is not null and o1_0.text=?
-- KindsOfCriteria.restrictedInnerAndPath
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=? order by o1_0.text
-- KindsOfCriteria.restrictedIsNull
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id is null
-- KindsOfCriteria.restrictedJoined
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- KindsOfCriteria.restrictedJoinedAndIt
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where a1_0.offer_id is not null and o1_0.text=?
-- KindsOfCriteria.restrictedJoinedAndPath
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) join offer o2_0 on o2_0.id=a1_0.offer_id and (o2_0.hidden = false) where o2_0.text=? order by o1_0.text
-- KindsOfCriteria.restrictedJoinedId
select a1_0.id,a1_0.offer_id from ad a1_0 left join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.id is not null order by o1_0.id
-- KindsOfCriteria.restrictedListFetchPage
select b1_0.id,b1_0.name,n1_0.board_id,n1_0.id,n1_0.hidden,n1_0.text from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false)
-- KindsOfCriteria.restrictedListJoined
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.text=?
-- KindsOfCriteria.restrictedListJoinedId
select b1_0.id,b1_0.name from board b1_0 left join notice n1_0 on b1_0.id=n1_0.board_id and (n1_0.hidden = false) where n1_0.id is not null order by n1_0.id
-- KindsOfCriteria.restrictedOrder
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) order by o1_0.text
-- KindsOfCriteria.restrictedWhere
select a1_0.id,a1_0.offer_id from ad a1_0 join offer o1_0 on o1_0.id=a1_0.offer_id and (o1_0.hidden = false) where o1_0.text=?
-- KindsOfCriteria.restrictedWhereId
select a1_0.id,a1_0.offer_id from ad a1_0 where a1_0.offer_id=?
-- KindsOfCriteria.sameKeyFetchPage
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id fetch first ? rows only
-- KindsOfCriteria.sameKeyFetchedAndPath
select i1_0.id,l1_0.id,l1_0.text,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.text=? and l2_0.id is not null
-- KindsOfCriteria.sameKeyInnerAndIt
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null and l1_0.text=?
-- KindsOfCriteria.sameKeyInnerAndPath
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=? order by l1_0.text
-- KindsOfCriteria.sameKeyIsNull
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is null
-- KindsOfCriteria.sameKeyJoined
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- KindsOfCriteria.sameKeyJoinedAndIt
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.id is not null and l1_0.text=?
-- KindsOfCriteria.sameKeyJoinedAndPath
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id join letter l2_0 on l2_0.id=i1_0.id where l2_0.text=? order by l1_0.text
-- KindsOfCriteria.sameKeyJoinedId
select i1_0.id,i1_0.number from invoice i1_0 left join letter l1_0 on l1_0.id=i1_0.id where l1_0.id is not null order by l1_0.id
-- KindsOfCriteria.sameKeyOrder
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id order by l1_0.text
-- KindsOfCriteria.sameKeyWhere
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.text=?
-- KindsOfCriteria.sameKeyWhereId
select i1_0.id,i1_0.number from invoice i1_0 join letter l1_0 on l1_0.id=i1_0.id where l1_0.id=?
-- KindsOfCriteria.valuesFetchPage
select d1_0.id,d1_0.name,n1_0.display_id,n1_0.notes from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id
-- KindsOfCriteria.valuesJoined
select d1_0.id,d1_0.name from display d1_0 left join display_notes n1_0 on d1_0.id=n1_0.display_id where n1_0.notes=?
