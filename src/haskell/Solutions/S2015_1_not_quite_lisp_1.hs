module Solutions.S2015_1_not_quite_lisp_1 (solution) where

import qualified Data.ByteString as BS
import Data.Word (Word8)

solution :: IO ()
solution = do
  dat <- BS.readFile "src/data/2015_1_not_quite_lisp.txt"
  putStr (concatMap (\b -> show b ++ "\n\n") (BS.unpack dat))
  let floorValue = BS.foldl' step (0 :: Int) dat
  putStrLn ("Final floor: " ++ show floorValue)

step :: Int -> Word8 -> Int
step f b
  | b == 40 = f + 1
  | b == 41 = f - 1
  | otherwise = f
