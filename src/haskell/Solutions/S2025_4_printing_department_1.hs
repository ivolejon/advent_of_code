module Solutions.S2025_4_printing_department_1 where

import Data.Array (Array, listArray, (!))

bounds :: Int
bounds = 135

positions :: [(Int, Int)]
positions =
  [ (-1, -1) -- Up-Left
  , (0, -1)  -- Up
  , (1, -1)  -- Up-Right
  , (1, 0)   -- Right
  , (1, 1)   -- Down-Right
  , (0, 1)   -- Down
  , (-1, 1)  -- Down-Left
  , (-1, 0)  -- Left
  ]

isValidPosition :: Int -> Int -> Bool
isValidPosition x y =
  not (x < 0 || y < 0 || x > bounds - 1 || y > bounds - 1)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_4_printing_department.txt"
  let rows = lines content
      grid = listArray ((0, 0), (bounds - 1, bounds - 1)) (concat rows) :: Array (Int, Int) Char
      rollsAround r i =
        length
          [ ()
          | (dr, dc) <- positions
          , let x = r + dr
          , let y = i + dc
          , isValidPosition x y
          , grid ! (x, y) == '@'
          ]
      countAt r i
        | grid ! (r, i) == '.' = 0
        | rollsAround r i < 4 = 1
        | otherwise = 0
      total =
        sum
          [ countAt r i
          | r <- [0 .. bounds - 1]
          , i <- [0 .. bounds - 1]
          ]
  putStr ("\nTotal: " ++ show total)
