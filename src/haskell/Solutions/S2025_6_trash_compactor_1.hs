module Solutions.S2025_6_trash_compactor_1 where

import Data.Char (isDigit)
import Data.List (transpose)

data Op = Add | Mul | None deriving (Eq)

data Item = Item
  { itemValue :: Integer
  , itemOp :: Op
  }

isIntString :: String -> Bool
isIntString [] = False
isIntString ('-':ds) = not (null ds) && all isDigit ds
isIntString s = all isDigit s

parseItem :: String -> Item
parseItem s
  | isIntString s = Item (read s) None
  | s == "+" = Item 0 Add
  | s == "*" = Item 0 Mul
  | otherwise = Item 0 None

processColumn :: [Item] -> (Integer, [String])
processColumn col =
  let vals = map itemValue (init col)
      op = itemOp (last col)
      start = if op == Mul then 1 else 0
      step acc v = if op == Mul then acc * v else acc + v
      total = foldl step start vals
      outLines = map show vals ++ ["Result: " ++ show total]
  in (total, outLines)

solution :: IO ()
solution = do
  content <- readFile "src/data/2025_6_trash_compactor.txt"
  let ls = filter (not . null) (lines content)
      rows = map (map parseItem . words) ls
      cols = transpose rows
      results = map processColumn cols
      finalSum = sum (map fst results)
      outLines = concatMap snd results ++ ["Final sum: " ++ show finalSum]
  mapM_ putStrLn outLines
