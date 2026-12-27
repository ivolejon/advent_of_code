module Solutions.S2025_3_lobby_1 where

import Data.Char (digitToInt)

firstBest :: String -> Int -> (Int, Int)
firstBest row len = go 0 0 0
  where
    go index best bestPos
      | index == len - 1 = (best, bestPos)
      | value == 9 = (value, index)
      | value > best = go (index + 1) value index
      | otherwise = go (index + 1) best bestPos
      where
        value = digitToInt (row !! index)

secondBest :: String -> Int -> Int -> Int
secondBest row len vp = go 0 0 vp
  where
    go index best currentVp
      | index >= len = best
      | index <= currentVp = go (index + 1) best currentVp
      | value == 9 = value
      | value > best = go (index + 1) value index
      | otherwise = go (index + 1) best currentVp
      where
        value = digitToInt (row !! index)

solveRow :: String -> Integer
solveRow row =
  let len = length row
      (v1, vp) = firstBest row len
      v2 = secondBest row len vp
  in toInteger (v1 * 10 + v2)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_3_lobby.txt"
  let rows = lines content
      total = sum (map solveRow rows)
  putStrLn ("Sum: " ++ show total)
