package shop

import "gorm.io/gorm"

type Customer struct {
	ID    uint
	Email string
}

type Order struct {
	gorm.Model
	CustomerID uint
	Customer   Customer
	Status     string
	Total      int64
}
