-- Loops.all
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.status=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.id<>? and o1_0.status=?
-- Loops.anyOfList
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.id=?) and o1_0.status=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.id=? or o1_0.id=?) and o1_0.status=?
-- Loops.bothInEither
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.status=? or o1_0.id=? and o1_0.status=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? and o1_0.status=? or o1_0.id=? and o1_0.status=? or o1_0.id=? and o1_0.status=?
-- Loops.chainInEachRound
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.buyer_id=?) and o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=?) and o1_0.status=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=?) and o1_0.status=?
-- Loops.criteriaAll
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.id<>?
-- Loops.criteriaEither
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and 1<>1
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=?)
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=? or o1_0.id=?)
-- Loops.criteriaValues
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1=0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?)
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?,?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?,?,?)
-- Loops.either
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.id=? or o1_0.id=?
-- Loops.eitherAfterOne
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.id>?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.status=? or o1_0.id=?) and o1_0.id>?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.status=? or o1_0.id=? or o1_0.id=?) and o1_0.id>?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.status=? or o1_0.id=? or o1_0.id=? or o1_0.id=?) and o1_0.id>?
-- Loops.eitherBesides
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.id=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=? or o1_0.id=?)
-- Loops.eitherInAll
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.status=?) and (o1_0.id=? or o1_0.status=?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where (o1_0.id=? or o1_0.status=?) and (o1_0.id=? or o1_0.status=?) and (o1_0.id=? or o1_0.status=?)
-- Loops.eitherInAnd
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and o1_0.id=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? and (o1_0.id=? or o1_0.id=? or o1_0.id=?)
-- Loops.flatInEachRound
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or (o1_0.id=? or o1_0.buyer_id=?)
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or (o1_0.id=? or o1_0.buyer_id=?) or (o1_0.id=? or o1_0.buyer_id=?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=? or (o1_0.id=? or o1_0.buyer_id=?) or (o1_0.id=? or o1_0.buyer_id=?) or (o1_0.id=? or o1_0.buyer_id=?)
-- Loops.listOfConditions
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.id<>?
-- Loops.listOfValues
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where 1=2
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?,?)
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id in (?,?,?)
-- Loops.onTheQuery
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.status=?
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.status=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.status=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id<>? and o1_0.id<>? and o1_0.id<>? and o1_0.status=?
-- Loops.twoInEachRound
0 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0
1 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.buyer_id=?
2 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=?
3 select o1_0.id,o1_0.created_at,o1_0.buyer_id,o1_0.placed_at,o1_0.referred_by_id,o1_0.status from orders o1_0 where o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=? or o1_0.id=? or o1_0.buyer_id=?
