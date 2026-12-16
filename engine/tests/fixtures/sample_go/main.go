package main

import (
	"fmt"

	"example.com/shop/handlers"
)

func main() {
	user := handlers.NewUser("Ada")
	fmt.Println(user.Greet())
	handlers.ApplyDiscount(1200)
}
