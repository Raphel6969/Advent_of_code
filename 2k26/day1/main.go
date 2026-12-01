package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
	"strconv"
)

type Pair struct {
	num   int
	count int
}

func main() {
	ans := 1
	file, err := os.Open("input.txt")
	if err != nil {
		panic(err)
	}
	defer file.Close()

	scanner := bufio.NewScanner(file)

	m := make(map[int]int)
	var pairs []Pair

	for scanner.Scan() {
		if err := scanner.Err(); err != nil {
			panic(err)
		}
		num, err := strconv.Atoi(scanner.Text())
		if err != nil {
			panic(err)
		}

		m[num]++
	}

	for num, count := range m {
		pairs = append(pairs, Pair{num, count})
	}

	sort.Slice(pairs, func(i, j int) bool {
		return pairs[i].count > pairs[j].count
	})

	for i, p := range pairs {
		if i == 3 {
			break
		}
		ans *= p.num
	}

	fmt.Println("Max three: ")
	fmt.Println(ans)

	sort.Slice(pairs, func(i, j int) bool {
		return pairs[i].count < pairs[j].count
	})

	ans = 1
	for i, p := range pairs {
		if i == 3 {
			break
		}
		ans *= p.num
	}

	fmt.Println("Least Three: ")
	fmt.Println(ans)
}
