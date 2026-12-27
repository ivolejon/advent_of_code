module Solutions.S2025_4_printing_department_2 where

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

coords :: [(Int, Int)]
coords = [(r, i) | r <- [0 .. bounds - 1], i <- [0 .. bounds - 1]]

step :: Array (Int, Int) Char -> (Array (Int, Int) Char, Int)
step grid =
  let cellResult (r, i) =
        let c = grid ! (r, i)
        in if c == '.'
             then ('.', 0)
             else
               let rollsAround =
                     length
                       [ ()
                       | (dr, dc) <- positions
                       , let x = r + dr
                       , let y = i + dc
                       , isValidPosition x y
                       , grid ! (x, y) == '@'
                       ]
               in if rollsAround < 4
                    then ('.', 1)
                    else (c, 0)
      results = map cellResult coords
      nextGrid =
        listArray
          ((0, 0), (bounds - 1, bounds - 1))
          (map fst results) :: Array (Int, Int) Char
      removed = sum (map snd results)
  in (nextGrid, removed)

loop :: Array (Int, Int) Char -> Int -> IO ()
loop grid totalRolls = do
  let (nextGrid, counter) = step grid
      newTotal = totalRolls + counter
  putStr ("\nTotal: " ++ show counter)
  if counter == 0
    then putStr ("Final total rolls: " ++ show newTotal ++ "\n")
    else loop nextGrid newTotal

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_4_printing_department.txt"
  let rows = lines content
      grid = listArray ((0, 0), (bounds - 1, bounds - 1)) (concat rows) :: Array (Int, Int) Char
  loop grid 0
