package handlers

import "strings"

type User struct {
	Name string
}

func NewUser(name string) *User {
	return &User{Name: name}
}

func (u *User) Greet() string {
	return "hello " + strings.TrimSpace(u.Name)
}

func ApplyDiscount(price int) int {
	if price > 1000 {
		return price - 100
	}
	return price
}
