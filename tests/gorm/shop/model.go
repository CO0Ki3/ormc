// Package shop is the same small domain as in tests/hibernate, the way it is written with GORM.
package shop

import (
	"time"

	"gorm.io/gorm"
)

type OrderStatus string

const (
	Placed    OrderStatus = "PLACED"
	Paid      OrderStatus = "PAID"
	Shipped   OrderStatus = "SHIPPED"
	Cancelled OrderStatus = "CANCELLED"
)

type Address struct {
	City    string
	ZipCode string
}

type Customer struct {
	gorm.Model
	Name    string
	Email   string `gorm:"uniqueIndex;size:200"`
	Phone   *string
	Active  bool
	Address Address `gorm:"embedded;embeddedPrefix:address_"`
	Orders  []Order
	Profile *Profile
}

type Profile struct {
	CustomerID uint `gorm:"primaryKey"`
	Motto      string
}

type Order struct {
	ID         uint `gorm:"primaryKey"`
	CreatedAt  time.Time
	UpdatedAt  time.Time
	DeletedAt  gorm.DeletedAt `gorm:"index"`
	CustomerID uint
	Customer   Customer
	Status     OrderStatus `gorm:"size:20"`
	Total      int64
	PlacedAt   *time.Time
	Note       string      `gorm:"column:remark"`
	Lines      []OrderLine `gorm:"foreignKey:OrderID"`
	Tags       []Tag       `gorm:"many2many:order_tags"`
}

type OrderLine struct {
	ID        uint
	OrderID   uint
	Order     *Order
	SKU       string
	Quantity  int
	UnitPrice int64
}

type Tag struct {
	Code  string `gorm:"primaryKey;size:40"`
	Label string
}

// Review has a table with another name, a field that is only read, and one that is no column.
type Review struct {
	ID        int64
	OrderID   uint
	Body      string
	Rating    int     `gorm:"default:5"`
	Token     string  `gorm:"default:(uuid())"`
	Average   float64 `gorm:"->"`
	Draft     string  `gorm:"-"`
	CreatedAt int64   `gorm:"autoCreateTime:milli"`
}

func (Review) TableName() string {
	return "product_reviews"
}

// OrderRow takes some columns of an order.
type OrderRow struct {
	ID    uint
	Total int64
}

type StatusCount struct {
	Status OrderStatus
	Count  int64
}
