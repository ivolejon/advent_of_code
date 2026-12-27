module Solutions.S2015_2_i_was_told_there_would_be_no_math_1 (solution) where

import Data.Char (ord)

data_path :: FilePath
data_path = "src/data/2015_2_i_was_told_there_would_be_no_math.txt"

splitOn :: Char -> String -> [String]
splitOn c s =
    case break (== c) s of
        (part, []) -> [part]
        (part, _ : rest) -> part : splitOn c rest

readDim :: String -> Integer
readDim = foldl (\acc ch -> acc * 10 + toInteger (ord ch - ord '0')) 0

parseDims :: String -> (Integer, Integer, Integer)
parseDims row =
    case map readDim (splitOn 'x' row) of
        [a, b, c] -> (a, b, c)
        _ -> error ("Invalid format: " ++ row)

totalArea :: (Integer, Integer, Integer) -> Integer
totalArea (a, b, c) =
    let area1 = a * b
        area2 = b * c
        area3 = a * c
        smallest = min area1 (min area2 area3)
    in 2 * (area1 + area2 + area3) + smallest

solution :: IO ()
solution = do
    contents <- readFile data_path
    let rows = filter (not . null) (lines contents)
    areas <- mapM (processRow) rows
    putStrLn ("Total area of wrapping: " ++ show (sum areas))
  where
    processRow row = do
        let area = totalArea (parseDims row)
        putStrLn (row ++ ": " ++ show area)
        return area
