package handlers

import (
	. "fmt"
	"strings"
)

type (
	User struct {
		Name string
	}
	ID     = string
	Amount int
	Greeter interface {
		Greet() string
	}
	Mapper func(
		price int,
	) int
)

type Stack[T any] struct {
	items []T
}

func NewUser(name string) *User {
	return &User{Name: name}
}

func (u *User) Greet() string {
	_ = Sprint(u.Name)
	return "hello " + strings.TrimSpace(u.Name)
}

func (s *Stack[T]) Push(item T) {
	s.items = append(s.items, item)
}

func ApplyDiscount(price int) int {
	if price > 1000 {
		return price - 100
	}
	return price
}

func MapValues(fn func(map[string]interface{}) int) int {
	return fn(map[string]interface{}{"n": 1})
}
