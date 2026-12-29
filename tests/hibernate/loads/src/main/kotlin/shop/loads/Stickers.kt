package shop.loads

import jakarta.persistence.*

/** Final, since no plugin opens the classes here. */
@Entity
class Sticker(
    @Id var id: Long? = null,
    var text: String? = null,
)

@Entity
open class Stamp(
    @Id open var id: Long? = null,
    open var text: String? = null,
)

@Entity
open class Coupon(
    @Id open var id: Long? = null,
    @ManyToOne(fetch = FetchType.LAZY) open var voucher: Voucher? = null,
    @ManyToOne(fetch = FetchType.LAZY) open var flyer: Flyer? = null,
    @ManyToOne(fetch = FetchType.LAZY) open var sticker: Sticker? = null,
    @ManyToOne(fetch = FetchType.LAZY) open var stamp: Stamp? = null,
)

@Entity
open class CouponUse(
    @Id open var id: Long? = null,
    @ManyToOne open var coupon: Coupon? = null,
)
